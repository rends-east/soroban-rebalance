# AURA Protocol

**Automated liquidity rebalancing vaults for Stellar.** Deposit a pair, and the
vault keeps your concentrated liquidity in range, auto-compounds rewards, and
enforces risk limits — entirely on-chain in Soroban.

![soroban-sdk](https://img.shields.io/badge/soroban--sdk-26-blueviolet.svg)

> **Status: early, active development.** The architecture is finalized and the
> two contracts compile to WASM with a green test suite. The economic core —
> share accounting, the drift-band strategy, fee math, and the oracle guards —
> is implemented and unit-tested. The external protocol integrations (Aquarius
> position I/O, Reflector reads, Soroswap reward routing) are scaffolded behind
> typed interfaces and are the current focus. See the [Roadmap](#roadmap).

---

## The problem

Concentrated liquidity earns far more in fees per dollar than full-range AMM
liquidity — but only while the price stays inside the range you picked. The
moment price exits your range you stop earning fees and end up fully converted
into the losing side of the pair.

Managing that by hand is a part-time job: watch the price, pay to re-center the
range before it drifts too far, then separately claim incentive rewards and
manually swap + reinvest them. Most liquidity providers underperform a simple
hold because they can't (or don't) do this consistently.

## What AURA does

AURA is a non-custodial vault you deposit a token pair into. From there the
contract handles the entire lifecycle:

- **Stays in range.** A drift-band strategy keeps the position centered on the
  current price and re-centers it when price drifts toward an edge.
- **Auto-compounds.** Reward emissions and accrued swap fees are claimed,
  converted back into the pair, and reinvested into the position.
- **Enforces risk on-chain.** TVL and deposit caps, a price-deviation circuit
  breaker, per-rebalance step limits, and swap price-impact bounds are checked
  inside the contract — not in an off-chain bot you have to trust.
- **Issues shares.** Depositors receive vault shares representing a pro-rata
  claim on the position's value plus any idle balances.

Everything that touches funds is enforced by the Soroban contract. Keepers can
trigger rebalances and harvests, but they cannot move the position outside the
configured economic bounds.

## Why Stellar / Soroban

The whole design depends on having concentrated liquidity, a trustworthy price
feed, and a router — all available natively and cheaply on Stellar:

| Building block | Used for                                              |
|----------------|-------------------------------------------------------|
| **Aquarius**   | Concentrated-liquidity pools + AQUA reward emissions  |
| **Reflector**  | On-chain price oracle (freshness + deviation guarded) |
| **Soroswap**   | Routing for converting rewards back into pool assets  |

Soroban lets the strategy *and* the risk controls live on-chain as enforceable
code. Cheap fees and fast finality make frequent rebalancing economical, which
is exactly what an in-range concentrated position needs.

## How it works

```text
           deposit(a, b)                                    withdraw(shares)
   user ───────────────▶┌───────────────────────────┐◀───────────────────── user
   shares ◀─────────────│        AURA Vault          │─────────────────────▶ assets
                        │                            │
                        │  deploy / re-center / pull │
                        ▼                            ▼
                  ┌──────────────┐  price reads ┌──────────────────┐
                  │  Aquarius    │◀────────────▶│  OracleAdapter    │
                  │  CL pool     │              │  (Reflector +     │
                  └──────┬───────┘              │   guards)         │
            AQUA + fees  │                      └──────────────────┘
                         ▼
   keeper ─ harvest() ─▶ claim ─▶ swap via Soroswap (out_min) ─▶ reinvest
   keeper ─ rebalance() ─▶ strategy checks drift + cooldown ─▶ re-center (guarded)
```

1. **Deposit.** Assets come in, shares are minted pro-rata to the value added.
2. **Rebalance** (permissionless keeper call). The drift-band strategy decides
   whether to re-center; risk guards bound how far the position may move.
3. **Harvest** (permissionless keeper call). Rewards + fees are claimed, swapped
   with a slippage bound, and reinvested. The performance fee is taken here.
4. **Withdraw.** Shares are burned and the pro-rata slice of assets returned.

## Architecture

AURA ships as **two deployable contracts**:

| Contract             | Responsibility                                                        |
|----------------------|-----------------------------------------------------------------------|
| **`vault`**          | The monolith. Shares, position I/O, strategy, rewards, risk, and fees.|
| **`oracle_adapter`** | The single source of price truth. Normalizes Reflector feeds + guards.|

The vault is intentionally **monolithic**: the share/position/strategy/risk/fee
modules are internal Rust modules compiled into one WASM, not separate contracts.
Cross-contract calls in Soroban add resource-budget cost on the hot path and
widen the audit surface. The oracle is the one piece kept separate, so the price
source can be swapped or upgraded behind a stable interface without touching
vault funds.

Internal module map of the `vault` contract:

```text
                       ┌──────────────────────────────────────────────────┐
   deposit / withdraw ─▶│ vault_core       shares ⇄ underlying value        │
            rebalance ─▶│ range_strategy   drift-band target range          │
                       │ position_manager  Aquarius position lifecycle      │
              harvest ─▶│ reward_harvester  claim → swap(out_min) → reinvest │
         every action ─▶│ risk_guard        limits · modes · breaker         │
                       │ fee_module        performance + management fees     │
                       └──────────────────────────────────────────────────┘
                                         │ get_price()
                                         ▼
                              oracle_adapter (separate contract)
```

## Repository layout

```text
.
├── Cargo.toml                      # workspace (release profile tuned for WASM)
├── rust-toolchain.toml             # pinned toolchain + wasm32v1-none target
├── .cargo/config.toml              # `cargo wasm` build alias
├── contracts/
│   ├── vault/                      # → aura_vault.wasm
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs              # public ABI (entrypoints)
│   │       ├── vault_core.rs       # share issuance / redemption + value accounting
│   │       ├── position_manager.rs # Aquarius concentrated-position lifecycle
│   │       ├── range_strategy.rs   # drift-band targeting logic
│   │       ├── reward_harvester.rs # claim + convert + compound pipeline
│   │       ├── risk_guard.rs       # limits, mode gating, deviation breaker
│   │       ├── fee_module.rs       # performance + management fee math
│   │       ├── storage.rs / types.rs / events.rs / interface.rs / error.rs
│   │       └── test.rs
│   └── oracle_adapter/             # → aura_oracle_adapter.wasm
│       ├── Cargo.toml
│       └── src/                    # reflector client, normalization, guards, tests
└── README.md
```

## Build

Prerequisites:

- Rust (stable) with the `wasm32v1-none` target — `rust-toolchain.toml` pins both.
- [Stellar CLI](https://developers.stellar.org/docs/tools/cli) (`stellar`), for
  building optimized WASM and deploying.

```bash
# Build deployable WASM for both contracts
cargo build --target wasm32v1-none --release     # or: stellar contract build
```

Artifacts land in `target/wasm32v1-none/release/aura_vault.wasm` and
`aura_oracle_adapter.wasm`.

## Test

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Current suite — pure logic is fully covered; the external-integration tests are
`#[ignore]`d until the protocol wiring lands:

| Suite                                 | Tests          | Covers                                      |
|---------------------------------------|----------------|---------------------------------------------|
| `vault` — pure logic                  | 10             | share math, drift-band, fees, deviation     |
| `vault` — contract lifecycle          | 5              | init, mode gating, auth, deposit guards     |
| `vault` — integration (ignored)       | 4              | pending Aquarius / Soroswap wiring          |
| `oracle_adapter` — pure logic         | 3              | freshness, deviation, decimal normalization |
| `oracle_adapter` — contract lifecycle | 2              | init, config round-trip                     |
| `oracle_adapter` — integration (ignored) | 1           | pending Reflector wiring                    |
| **Total**                             | **25** (20 passing, 5 ignored) |                             |

## Deployment

Not yet deployed. Contract IDs will be published here per network as the
integrations land.

| Contract         | Testnet | Mainnet |
|------------------|---------|---------|
| `vault`          | —       | —       |
| `oracle_adapter` | —       | —       |

External dependencies are network-specific; their contract IDs are read from
the live [Aquarius](https://aqua.network), [Reflector](https://reflector.network),
and [Soroswap](https://soroswap.finance) deployments and passed into the vault
at `initialize`.

## Security

- **On-chain risk controls.** TVL / deposit caps, pool-ownership limit, max
  rebalance step, swap price-impact bound, and a minimum-liquidity-depth check.
- **Price circuit breaker.** Every strategy action validates the oracle price
  against freshness (max-age) and deviation thresholds; readings that fail trap.
- **Operating modes** give a graceful wind-down and an emergency stop:

  | Mode              | deposit | withdraw | rebalance / harvest |
  |-------------------|:-------:|:--------:|:-------------------:|
  | `Active`          |   ✅    |    ✅    |         ✅          |
  | `WithdrawalsOnly` |   ❌    |    ✅    |         ❌          |
  | `Paused`          |   ❌    |    ❌    |         ❌          |

- **Overflow checks stay on in release** — a silent wrap-around in financial
  math is a vulnerability, so the contract traps instead.

## Design decisions worth flagging

- **Monolithic vault, separate oracle.** Keeps the money path free of
  cross-contract hops (cheaper, smaller audit surface) while isolating the one
  component most likely to need swapping.
- **Pure logic, separated and tested.** Share math, drift-band targeting, fee
  math, and deviation checks are pure functions with no storage or `env`, so
  they're exhaustively unit-testable and independent of the SDK.
- **Slippage bounds on every swap.** Reward conversion goes through the router
  with an `out_min` derived from the configured max price impact — never a
  market order at any price.
- **Drift-band over continuous rebalancing.** Re-centering only near band edges,
  with an anti-churn cooldown, avoids bleeding value to fees on every tick.

