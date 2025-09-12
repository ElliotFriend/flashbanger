pub const WASM: &[u8] = soroban_sdk::contractfile!(
    file = "soroswap_pool.wasm",
    sha256 = "8447525edd62f72ffaf52136358034657ea0511a8fec1cd0ebde649f86cca464"
);
#[soroban_sdk::contractargs(name = "PoolArgs")]
#[soroban_sdk::contractclient(name = "PoolClient")]
pub trait Contract {
    fn total_supply(env: soroban_sdk::Env) -> i128;
    fn allowance(
        env: soroban_sdk::Env,
        from: soroban_sdk::Address,
        spender: soroban_sdk::Address,
    ) -> i128;
    fn approve(
        env: soroban_sdk::Env,
        from: soroban_sdk::Address,
        spender: soroban_sdk::Address,
        amount: i128,
        expiration_ledger: u32,
    );
    fn balance(env: soroban_sdk::Env, id: soroban_sdk::Address) -> i128;
    fn transfer(
        env: soroban_sdk::Env,
        from: soroban_sdk::Address,
        to: soroban_sdk::Address,
        amount: i128,
    );
    fn transfer_from(
        env: soroban_sdk::Env,
        spender: soroban_sdk::Address,
        from: soroban_sdk::Address,
        to: soroban_sdk::Address,
        amount: i128,
    );
    fn burn(env: soroban_sdk::Env, from: soroban_sdk::Address, amount: i128);
    fn burn_from(
        env: soroban_sdk::Env,
        spender: soroban_sdk::Address,
        from: soroban_sdk::Address,
        amount: i128,
    );
    fn decimals(env: soroban_sdk::Env) -> u32;
    fn name(env: soroban_sdk::Env) -> soroban_sdk::String;
    fn symbol(env: soroban_sdk::Env) -> soroban_sdk::String;
    fn initialize(
        env: soroban_sdk::Env,
        factory: soroban_sdk::Address,
        token_0: soroban_sdk::Address,
        token_1: soroban_sdk::Address,
    ) -> Result<(), SoroswapPairError>;
    fn token_0(env: soroban_sdk::Env) -> soroban_sdk::Address;
    fn token_1(env: soroban_sdk::Env) -> soroban_sdk::Address;
    fn factory(env: soroban_sdk::Env) -> soroban_sdk::Address;
    fn deposit(env: soroban_sdk::Env, to: soroban_sdk::Address) -> Result<i128, SoroswapPairError>;
    fn swap(
        env: soroban_sdk::Env,
        amount_0_out: i128,
        amount_1_out: i128,
        to: soroban_sdk::Address,
    ) -> Result<(), SoroswapPairError>;
    fn withdraw(
        env: soroban_sdk::Env,
        to: soroban_sdk::Address,
    ) -> Result<(i128, i128), SoroswapPairError>;
    fn skim(env: soroban_sdk::Env, to: soroban_sdk::Address);
    fn sync(env: soroban_sdk::Env);
    fn get_reserves(env: soroban_sdk::Env) -> (i128, i128);
    fn k_last(env: soroban_sdk::Env) -> i128;
}
#[soroban_sdk::contracttype(export = false)]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct AllowanceDataKey {
    pub from: soroban_sdk::Address,
    pub spender: soroban_sdk::Address,
}
#[soroban_sdk::contracttype(export = false)]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct AllowanceValue {
    pub amount: i128,
    pub expiration_ledger: u32,
}
#[soroban_sdk::contracttype(export = false)]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct DepositEvent {
    pub amount_0: i128,
    pub amount_1: i128,
    pub liquidity: i128,
    pub new_reserve_0: i128,
    pub new_reserve_1: i128,
    pub to: soroban_sdk::Address,
}
#[soroban_sdk::contracttype(export = false)]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct SwapEvent {
    pub amount_0_in: i128,
    pub amount_0_out: i128,
    pub amount_1_in: i128,
    pub amount_1_out: i128,
    pub to: soroban_sdk::Address,
}
#[soroban_sdk::contracttype(export = false)]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct WithdrawEvent {
    pub amount_0: i128,
    pub amount_1: i128,
    pub liquidity: i128,
    pub new_reserve_0: i128,
    pub new_reserve_1: i128,
    pub to: soroban_sdk::Address,
}
#[soroban_sdk::contracttype(export = false)]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct SyncEvent {
    pub new_reserve_0: i128,
    pub new_reserve_1: i128,
}
#[soroban_sdk::contracttype(export = false)]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct SkimEvent {
    pub skimmed_0: i128,
    pub skimmed_1: i128,
}
#[soroban_sdk::contracttype(export = false)]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct TokenMetadata {
    pub decimal: u32,
    pub name: soroban_sdk::String,
    pub symbol: soroban_sdk::String,
}
#[soroban_sdk::contracttype(export = false)]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub enum DataKey {
    Allowance(AllowanceDataKey),
    Balance(soroban_sdk::Address),
    TotalSupply,
}
#[soroban_sdk::contracterror(export = false)]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub enum SoroswapPairError {
    InitializeAlreadyInitialized = 101,
    NotInitialized = 102,
    InitializeTokenOrderInvalid = 103,
    DepositInsufficientAmountToken0 = 104,
    DepositInsufficientAmountToken1 = 105,
    DepositInsufficientFirstLiquidity = 106,
    DepositInsufficientLiquidityMinted = 107,
    SwapInsufficientOutputAmount = 108,
    SwapNegativesOutNotSupported = 109,
    SwapInsufficientLiquidity = 110,
    SwapInvalidTo = 111,
    SwapInsufficientInputAmount = 112,
    SwapNegativesInNotSupported = 113,
    SwapKConstantNotMet = 114,
    WithdrawLiquidityNotInitialized = 115,
    WithdrawInsufficientSentShares = 116,
    WithdrawInsufficientLiquidityBurned = 117,
    UpdateOverflow = 118,
}
#[soroban_sdk::contracterror(export = false)]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub enum FactoryError {
    NotInitialized = 201,
    CreatePairIdenticalTokens = 202,
    CreatePairAlreadyExists = 203,
    InitializeAlreadyInitialized = 204,
    PairDoesNotExist = 205,
    IndexDoesNotExist = 206,
}
