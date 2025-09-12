#![no_std]
use moderc3156::ModErc3156Interface;

mod router_interface;
use crate::router_interface::RouterClient;
mod pool_interface;
use crate::pool_interface::PoolClient;

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, panic_with_error,
    token::TokenClient, Address, BytesN, Env,
};

#[contracttype]
pub enum DataKey {
    Admin,     // : address
    USDC,      // : address
    WETH,      // : address
    XLM,       // : address
    Router,    // : address
    Factory,   // : address
    BlendPool, // : address
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// The amount yielded is lower than the amount we borrowed
    InsufficientEndAmount = 6900,
    /// No admin address set
    NoAdmin = 6901,
    /// No borrowed amount, why are you even doing this?
    WhyEvenBother = 6902,
    /// Fee is not what we expected
    InvalidFee = 6903,
    /// Tokens have not actually been transferred to the contract
    InvalidAmount = 6904,
    /// No tokens resulted from the swap. womp womp.
    NoTokensReceived = 6905,
    /// We want to be sure we're starting with XLM for this test.
    InvalidStartingToken = 6906,
    /// The swap didn't result in the amount of tokens we wanted
    InsufficientTokensReceived = 6907,
}

#[contractevent]
pub struct Flashbang {
    #[topic]
    addr: Address,
    #[topic]
    token: Address,
    amount: i128,
    profit: i128,
}

#[contract]
pub struct FlashbangArbitrageContract;

#[contractimpl]
impl ModErc3156Interface for FlashbangArbitrageContract {
    fn exec_op(env: Env, caller: Address, token: Address, amount: i128, fee: i128) {
        caller.require_auth();

        // do some checks? probably?
        // amount needs to be more than 0, i suppose
        if amount <= 1 {
            panic_with_error!(&env, Error::WhyEvenBother);
        }

        // for this test, we're wanting to be sure that we're receiving XLM
        let xlm: Address = env.storage().instance().get(&DataKey::XLM).unwrap();
        if xlm != token {
            panic_with_error!(&env, Error::InvalidStartingToken);
        }

        // make sure the contract's balance _actually is_ the amount
        let xlm_client = TokenClient::new(&env, &token);
        let balance = xlm_client.balance(&env.current_contract_address());
        if balance != amount {
            panic_with_error!(&env, Error::InvalidAmount);
        }

        // fee needs to be == 0 (i guess? that's what the blend pool will invoke it with :shrug:)
        if fee != 0 {
            panic_with_error!(&env, Error::InvalidFee);
        }

        // get addresses
        let weth: Address = env.storage().instance().get(&DataKey::WETH).unwrap();
        let weth_client = TokenClient::new(&env, &weth);
        let usdc: Address = env.storage().instance().get(&DataKey::USDC).unwrap();
        let usdc_client = TokenClient::new(&env, &usdc);
        let router: Address = env.storage().instance().get(&DataKey::Router).unwrap();
        let factory: Address = env.storage().instance().get(&DataKey::Factory).unwrap();
        let blend_pool: Address = env.storage().instance().get(&DataKey::BlendPool).unwrap();
        let router_client = RouterClient::new(&env, &router);

        // Scenario: we've borrowed some XLM
        // 1. swap the XLM for wETH
        let pool0_address = router_client.pair_for(&factory, &xlm, &weth);
        let pool0_client = PoolClient::new(&env, &pool0_address);
        let (pool0_weth, pool0_xlm) = pool0_client.get_reserves();
        let max_weth = router_client.get_amount_out(&amount, &pool0_xlm, &pool0_weth);
        xlm_client.transfer_from(
            &caller,
            &env.current_contract_address(),
            &pool0_address,
            &amount,
        );
        pool0_client.swap(&max_weth, &0, &env.current_contract_address());
        let weth_received = weth_client.balance(&env.current_contract_address());

        if weth_received < max_weth {
            panic_with_error!(&env, Error::InsufficientTokensReceived);
        }

        // 2. swap the wETH for USDC
        let pool1_address = router_client.pair_for(&factory, &weth, &usdc);
        let pool1_client = PoolClient::new(&env, &pool1_address);
        let (pool1_usdc, pool1_weth) = pool1_client.get_reserves();
        let max_usdc = router_client.get_amount_out(&weth_received, &pool1_weth, &pool1_usdc);
        weth_client.transfer_from(
            &caller,
            &env.current_contract_address(),
            &pool1_address,
            &weth_received,
        );
        pool1_client.swap(&max_usdc, &0, &env.current_contract_address());
        let usdc_received = usdc_client.balance(&env.current_contract_address());

        if usdc_received < max_usdc {
            panic_with_error!(&env, Error::InsufficientTokensReceived);
        }

        // 3. swap the USDC back to (more) XLM
        let pool2_address = router_client.pair_for(&factory, &usdc, &xlm);
        let pool2_client = PoolClient::new(&env, &pool2_address);
        let (pool2_usdc, pool2_xlm) = pool2_client.get_reserves();
        let max_xlm = router_client.get_amount_out(&usdc_received, &pool2_usdc, &pool2_xlm);
        usdc_client.transfer_from(
            &caller,
            &env.current_contract_address(),
            &pool2_address,
            &usdc_received,
        );
        pool2_client.swap(&0, &max_xlm, &env.current_contract_address());
        let end_amount = xlm_client.balance(&env.current_contract_address());

        let repay_amount = amount + 1;
        if end_amount <= repay_amount {
            panic_with_error!(&env, Error::InsufficientEndAmount);
        }

        xlm_client.transfer_from(
            &caller,
            &env.current_contract_address(),
            &caller,
            &end_amount,
        );
        let current_ledger = env.ledger().sequence();

        xlm_client.approve(
            &caller,
            &blend_pool,
            &repay_amount,
            &current_ledger.next_multiple_of(100),
        );

        // emit an event to celebrate!
        Flashbang {
            addr: caller.clone(),
            token: token.clone(),
            amount: amount,
            profit: end_amount - repay_amount,
        }
        .publish(&env);
    }
}

#[contractimpl]
impl FlashbangArbitrageContract {
    pub fn __constructor(
        env: Env,
        admin: Address,
        usdc: Address,
        weth: Address,
        native: Address,
        router: Address,
        factory: Address,
        blend_pool: Address,
    ) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::USDC, &usdc);
        env.storage().instance().set(&DataKey::WETH, &weth);
        env.storage().instance().set(&DataKey::XLM, &native);
        env.storage().instance().set(&DataKey::Router, &router);
        env.storage().instance().set(&DataKey::Factory, &factory);
        env.storage()
            .instance()
            .set(&DataKey::BlendPool, &blend_pool);
    }

    pub fn upgrade(env: Env, wasm_hash: BytesN<32>) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .unwrap_or_else(|| panic_with_error!(&env, Error::NoAdmin));
        admin.require_auth();

        env.deployer().update_current_contract_wasm(wasm_hash);
    }

    pub fn withdraw(env: Env, token: Address) -> i128 {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .unwrap_or_else(|| panic_with_error!(&env, Error::NoAdmin));
        let token_client = TokenClient::new(&env, &token);
        let balance = token_client.balance(&env.current_contract_address());
        token_client.transfer(&env.current_contract_address(), &admin, &balance);
        return balance;
    }

    pub fn approve_admin(env: Env) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        // approve 1million tokens, for a week. overkill, but yeah
        let week_in_ledgers: u32 = 12 * 60 * 24 * 7;
        let expiration_ledger = env.ledger().sequence() + week_in_ledgers;
        let approved_amount: i128 = 1_000_000 * 10_000_000;

        // get the token addresses
        let native: Address = env.storage().instance().get(&DataKey::XLM).unwrap();
        let usdc: Address = env.storage().instance().get(&DataKey::USDC).unwrap();
        let weth: Address = env.storage().instance().get(&DataKey::WETH).unwrap();

        TokenClient::new(&env, &native).approve(
            &env.current_contract_address(),
            &admin,
            &approved_amount,
            &expiration_ledger,
        );
        TokenClient::new(&env, &usdc).approve(
            &env.current_contract_address(),
            &admin,
            &approved_amount,
            &expiration_ledger,
        );
        TokenClient::new(&env, &weth).approve(
            &env.current_contract_address(),
            &admin,
            &approved_amount,
            &expiration_ledger,
        );
    }

    pub fn set_admin(env: Env, new_admin: Address) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        env.storage().instance().set(&DataKey::Admin, &new_admin);
    }
}

mod test;
