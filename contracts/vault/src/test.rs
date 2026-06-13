use crate::types::{FeeConfig, RiskParams, StrategyParams, VaultConfig, VaultMode};
use crate::{
    fee_module, range_strategy, risk_guard, vault_core, VaultContract, VaultContractClient,
};
use soroban_sdk::{testutils::Address as _, Address, Env};

// ---------------------------------------------------------------------------
// Pure logic — the math core, fully implemented and exercised directly.
// ---------------------------------------------------------------------------

#[test]
fn shares_first_deposit_is_one_to_one() {
    assert_eq!(vault_core::shares_for_deposit(1_000, 0, 0), 1_000);
}

#[test]
fn shares_are_prorata_to_value() {
    // Vault holds 2_000 value backing 1_000 shares (price/share = 2).
    // A 2_000-value deposit should mint 1_000 new shares.
    assert_eq!(vault_core::shares_for_deposit(2_000, 2_000, 1_000), 1_000);
}

#[test]
fn assets_for_shares_is_inverse() {
    assert_eq!(vault_core::assets_for_shares(1_000, 1_000, 2_000), 2_000);
    assert_eq!(vault_core::assets_for_shares(0, 1_000, 2_000), 0);
    assert_eq!(vault_core::assets_for_shares(500, 0, 2_000), 0);
}

#[test]
fn target_band_is_symmetric() {
    let (lower, upper) = range_strategy::target_band(10_000, 100); // +/- 1%
    assert_eq!(lower, 9_900);
    assert_eq!(upper, 10_100);
}

#[test]
fn rebalance_triggers_near_band_edge() {
    // Band [9_900, 10_100], width 200, threshold 10% -> 20 from each edge.
    assert!(range_strategy::needs_rebalance(9_915, 9_900, 10_100, 1_000));
    assert!(range_strategy::needs_rebalance(
        10_085, 9_900, 10_100, 1_000
    ));
    assert!(!range_strategy::needs_rebalance(
        10_000, 9_900, 10_100, 1_000
    ));
}

#[test]
fn degenerate_band_always_rebalances() {
    assert!(range_strategy::needs_rebalance(100, 200, 200, 0));
}

#[test]
fn cooldown_blocks_until_elapsed() {
    assert!(range_strategy::in_cooldown(100, 50, 100)); // 100 < 150
    assert!(!range_strategy::in_cooldown(200, 50, 100)); // 200 >= 150
}

#[test]
fn deviation_and_circuit_breaker() {
    assert_eq!(risk_guard::deviation_bps(10_000, 10_100), 100); // +1%
    assert_eq!(risk_guard::deviation_bps(10_000, 9_900), 100); // -1%
    assert!(risk_guard::within_deviation(10_000, 10_050, 100));
    assert!(!risk_guard::within_deviation(10_000, 10_200, 100));
}

#[test]
fn performance_fee_only_on_profit() {
    assert_eq!(fee_module::performance_fee(1_000, 1_000), 100); // 10%
    assert_eq!(fee_module::performance_fee(0, 1_000), 0);
    assert_eq!(fee_module::performance_fee(-50, 1_000), 0);
}

#[test]
fn management_fee_prorates_over_time() {
    // 2% annual on 1_000_000 over a full year = 20_000.
    assert_eq!(
        fee_module::management_fee(1_000_000, 200, 31_536_000),
        20_000
    );
    // Half a year -> half the fee.
    assert_eq!(
        fee_module::management_fee(1_000_000, 200, 15_768_000),
        10_000
    );
    assert_eq!(fee_module::management_fee(1_000_000, 200, 0), 0);
}

// ---------------------------------------------------------------------------
// Contract lifecycle — real entrypoints through the generated client.
// ---------------------------------------------------------------------------

fn sample_params(env: &Env) -> (VaultConfig, StrategyParams, RiskParams, FeeConfig) {
    let addr = || Address::generate(env);
    let config = VaultConfig {
        token_a: addr(),
        token_b: addr(),
        pool: addr(),
        oracle_adapter: addr(),
        reward_token: addr(),
        router: addr(),
    };
    let strategy = StrategyParams {
        band_half_width_bps: 100,
        drift_threshold_bps: 1_000,
        rebalance_cooldown: 3_600,
    };
    let risk = RiskParams {
        max_tvl: 0,
        max_deposit_per_user: 0,
        pool_ownership_limit_bps: 2_000,
        max_rebalance_step_bps: 500,
        max_price_impact_bps: 100,
        max_oracle_deviation_bps: 200,
        min_liquidity_depth: 0,
    };
    let fees = FeeConfig {
        performance_fee_bps: 1_000,
        management_fee_bps: 200,
        fee_recipient: addr(),
        last_accrual: 0,
    };
    (config, strategy, risk, fees)
}

fn setup(env: &Env) -> (VaultContractClient<'_>, Address) {
    let contract_id = env.register(VaultContract, ());
    let client = VaultContractClient::new(env, &contract_id);
    let admin = Address::generate(env);
    let (config, strategy, risk, fees) = sample_params(env);
    client.initialize(&admin, &config, &strategy, &risk, &fees);
    (client, admin)
}

#[test]
fn initialize_sets_state() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, admin) = setup(&env);
    assert_eq!(client.get_admin(), admin);
    assert_eq!(client.get_mode(), VaultMode::Active);
    assert_eq!(client.total_shares(), 0);
    assert_eq!(client.get_strategy().band_half_width_bps, 100);
    assert!(client.get_position().is_none());
}

#[test]
#[should_panic]
fn initialize_twice_panics() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);
    let (config, strategy, risk, fees) = sample_params(&env);
    let admin2 = Address::generate(&env);
    client.initialize(&admin2, &config, &strategy, &risk, &fees);
}

#[test]
fn admin_can_change_mode() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);
    client.set_mode(&VaultMode::Paused);
    assert_eq!(client.get_mode(), VaultMode::Paused);
    client.set_mode(&VaultMode::WithdrawalsOnly);
    assert_eq!(client.get_mode(), VaultMode::WithdrawalsOnly);
}

#[test]
#[should_panic]
fn deposit_zero_amount_panics() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);
    let user = Address::generate(&env);
    client.deposit(&user, &0, &0);
}

#[test]
#[should_panic]
fn deposit_when_paused_panics() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);
    client.set_mode(&VaultMode::Paused);
    let user = Address::generate(&env);
    client.deposit(&user, &100, &100);
}

// ---------------------------------------------------------------------------
// Integration stubs — un-ignored as the external protocol wiring lands.
// ---------------------------------------------------------------------------

#[test]
#[ignore = "pending Aquarius position integration"]
fn deposit_mints_prorata_shares() {}

#[test]
#[ignore = "pending Aquarius position integration"]
fn withdraw_burns_shares_and_returns_assets() {}

#[test]
#[ignore = "pending strategy + pool wiring"]
fn rebalance_shifts_band_when_price_drifts() {}

#[test]
#[ignore = "pending Soroswap reward conversion"]
fn harvest_compounds_and_takes_fee() {}
