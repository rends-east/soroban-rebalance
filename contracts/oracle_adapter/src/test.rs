use crate::oracle;
use crate::types::OracleConfig;
use crate::{OracleAdapter, OracleAdapterClient};
use soroban_sdk::{testutils::Address as _, Address, Env};

// ---- pure helpers ----

#[test]
fn freshness_respects_max_age() {
    assert!(oracle::is_fresh(100, 150, 100)); // 50s old <= 100
    assert!(oracle::is_fresh(100, 200, 100)); // exactly at the edge
    assert!(!oracle::is_fresh(100, 300, 100)); // 200s old > 100
}

#[test]
fn deviation_and_guard() {
    assert_eq!(oracle::deviation_bps(10_000, 9_900), 100); // 1%
    assert!(oracle::within_deviation(10_000, 10_050, 100));
    assert!(!oracle::within_deviation(10_000, 11_000, 100)); // 10% > 1%
}

#[test]
fn normalize_rescales_decimals() {
    assert_eq!(oracle::normalize(123, 14), 123); // already target
    assert_eq!(oracle::normalize(123, 12), 12_300); // scale up
    assert_eq!(oracle::normalize(1_230_000, 16), 12_300); // scale down
}

// ---- contract lifecycle ----

fn sample_config(env: &Env) -> OracleConfig {
    OracleConfig {
        reflector: Address::generate(env),
        base_asset: Address::generate(env),
        max_age: 300,
        max_deviation_bps: 200,
    }
}

#[test]
fn initialize_and_read_config() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(OracleAdapter, ());
    let client = OracleAdapterClient::new(&env, &id);
    let admin = Address::generate(&env);
    client.initialize(&admin, &sample_config(&env));
    assert_eq!(client.get_admin(), admin);
    assert_eq!(client.get_config().max_age, 300);
}

#[test]
#[should_panic]
fn initialize_twice_panics() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(OracleAdapter, ());
    let client = OracleAdapterClient::new(&env, &id);
    let admin = Address::generate(&env);
    client.initialize(&admin, &sample_config(&env));
    client.initialize(&admin, &sample_config(&env));
}

#[test]
#[ignore = "pending Reflector cross-contract wiring"]
fn get_price_enforces_freshness_and_deviation() {}
