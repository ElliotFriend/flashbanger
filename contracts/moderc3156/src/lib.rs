#![no_std]

use soroban_sdk::{contractclient, Address, Env};

/// This is a duplicate of the ERC-3156-inspired contract created by the fine
/// folks at [Xycloo Labs](https://xycloo.com/). Duplicating here, instead of
/// using as a workspace dependency, so I can use the new Whisk, Protocol 23
/// SDK. The Blend contracts depend on the version associated with
/// `https://github.com/xycloo/xycloans/tree/d9a7ae1`
#[contractclient(name = "FlashLoanClient")]
pub trait ModErc3156Interface {
    fn exec_op(env: Env, caller: Address, token: Address, amount: i128, fee: i128);
}
