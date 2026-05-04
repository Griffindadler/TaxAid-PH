# TaxAid Ledger

Transparent taxpayer-funded aid distribution using Stellar.

## Problem
Taxpayers cannot track how their contributions are redistributed, causing distrust and unfair subsidy access.

## Solution
Aid allocation and claiming is handled via Stellar smart contracts with full transparency.

## Timeline
- Day 1–2: Smart contract
- Day 3: UI
- Day 4: Integration
- Day 5: Demo

## Stellar Features Used
- Soroban smart contracts
- Token transfers
- Trustlines

## Vision and Purpose
To create a transparent system where taxpayers can verify how public funds are redistributed.

## Prerequisites
- Rust
- Soroban CLI

## Build
soroban contract build

## Test
cargo test

## Deploy
soroban contract deploy --wasm target/wasm32-unknown-unknown/release/taxaid_ledger.wasm

## Example
soroban contract invoke \
  --id CONTRACT_ID \
  --fn claim \
  --arg USER_ADDRESS

## License
MIT

## CONTRACT

https://stellar.expert/explorer/testnet/tx/782c5739ae21210fe74d0ff0c161a58e68a4760a448a241348ebc0d913c5d08f
https://lab.stellar.org/r/testnet/contract/CAKOQHOQ6TC6B3AVJO5ELBGRIIJOV4GZWRYF64KZRYM6TDRJUPHFEUXS
