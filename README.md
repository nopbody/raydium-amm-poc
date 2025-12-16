# raydium-amm-poc

Minimal runnable PoC for the Raydium AMM bug where `do_place_orders` reloads the coin vault from the PC vault account.

## Run

From this directory:

```bash
./run-poc.sh
```

Or directly:

```bash
cargo test
```

## What this demonstrates

The test constructs two different SPL Token account datas (simulating coin vault vs pc vault) with different `amount`s, then shows that the buggy pattern (unpacking coin vault from the pc vault account data) forces `coin_avaliable` to track the pc vault balance.
