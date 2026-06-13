//! Structured contract events. Each struct is one event; `#[topic]` fields
//! become indexed topics, the rest become the event payload.

use soroban_sdk::{contractevent, Address, Env};

use crate::types::VaultMode;

#[contractevent]
pub struct Initialized {
    #[topic]
    pub admin: Address,
}

#[contractevent]
pub struct ModeChanged {
    pub mode: VaultMode,
}

#[contractevent]
pub struct Deposited {
    #[topic]
    pub from: Address,
    pub shares: i128,
}

#[contractevent]
pub struct Withdrawn {
    #[topic]
    pub from: Address,
    pub shares: i128,
}

#[contractevent]
pub struct Rebalanced {
    pub lower_tick: i128,
    pub upper_tick: i128,
}

#[contractevent]
pub struct Harvested {
    pub reinvested: i128,
    pub fee: i128,
}

pub(crate) fn initialized(env: &Env, admin: &Address) {
    Initialized {
        admin: admin.clone(),
    }
    .publish(env);
}

pub(crate) fn mode_changed(env: &Env, mode: VaultMode) {
    ModeChanged { mode }.publish(env);
}

pub(crate) fn deposited(env: &Env, from: &Address, shares: i128) {
    Deposited {
        from: from.clone(),
        shares,
    }
    .publish(env);
}

pub(crate) fn withdrawn(env: &Env, from: &Address, shares: i128) {
    Withdrawn {
        from: from.clone(),
        shares,
    }
    .publish(env);
}

pub(crate) fn rebalanced(env: &Env, lower_tick: i128, upper_tick: i128) {
    Rebalanced {
        lower_tick,
        upper_tick,
    }
    .publish(env);
}

pub(crate) fn harvested(env: &Env, reinvested: i128, fee: i128) {
    Harvested { reinvested, fee }.publish(env);
}
