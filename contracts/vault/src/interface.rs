//! Typed client surfaces for the external contracts the vault talks to.
//!
//! These describe the *shape* of the calls the vault makes. Method names and
//! argument lists are pinned against each protocol's live ABI at integration
//! time; treat them as the integration contract, not the final signatures.

use soroban_sdk::{contractclient, Address, Env, Vec};

/// Aquarius concentrated-liquidity pool.
#[contractclient(name = "PoolClient")]
pub trait Pool {
    /// Add liquidity within the active range; returns minted liquidity / shares.
    fn deposit(env: Env, from: Address, amounts: Vec<i128>) -> Vec<i128>;
    /// Remove liquidity; returns the asset amounts paid out.
    fn withdraw(env: Env, to: Address, liquidity: i128) -> Vec<i128>;
    /// Claim accrued reward emissions for the caller.
    fn claim(env: Env, to: Address) -> i128;
    /// Current reserves, used for the liquidity-depth and ownership checks.
    fn get_reserves(env: Env) -> Vec<i128>;
}

/// Soroswap-style router used to convert harvested rewards into pool assets.
#[contractclient(name = "RouterClient")]
pub trait Router {
    /// Swap `amount_in`, reverting unless at least `amount_out_min` is received.
    fn swap_exact_tokens_for_tokens(
        env: Env,
        amount_in: i128,
        amount_out_min: i128,
        path: Vec<Address>,
        to: Address,
        deadline: u64,
    ) -> Vec<i128>;
}
