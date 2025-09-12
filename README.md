# Flashbang

A weird thing, that I might not build successfully...

## What am I trying to do?

I want to get a flashloan, and use it to leverage up my stuff, i guess

So, I could...

- borrow XLM
- swap to wETH
- lend wETH
- borrow more XLM
- swap again to wETH
- lend wETH

Or, maybe I could...

- borrow 10,000 XLM
- sell those for ~3912 USDC through soroswap (maybe the aggregator through aqua? wtf?)
- sell that ~3912 USDC for 10,030 XLM through aquarius
- repay 10,000 XLM
- keep the 30xlm profit?

the flash loan function footprint looks like this:

```rust
fn flash_loan(from: address, flash_loan: FlashLoan, requests: vec<Request>) -> Positions;
```

the flash loan struct looks like this:

```rust
#[contracttype]
struct FlashLoan {
    amount: i128,
    asset: address,
    contract: address
}
```

the request struct looks like this:

```rust
#[contracttype]
struct Request {
    address: address,
    amount: i128,
    request_type: u32
}
```

the action struct looks like this:

```rust
/// Transfer actions to be taken by the sender and pool
pub struct Actions {
    pub spender_transfer: Map<Address, i128>,
    pub pool_transfer: Map<Address, i128>,
    pub check_health: bool,
    pub check_max_util: Vec<Address>,
}
```

Here's what happens when the function is invoked. ([source](https://github.com/blend-capital/blend-contracts-v2/blob/ba22b487b2c5057a4ecc28b05b5193c28e4bd117/pool/src/contract.rs#L484-L494))

1. contract instance TTL is extended
2. `from` address is `require_auth()`'d
3. `pool::execute_submit_with_flash_loan(...)` is executed. all the arguments (`from`, `flash_loan`, and `requests`) are passed directly to this function.
   - ([source](https://github.com/blend-capital/blend-contracts-v2/blob/ba22b487b2c5057a4ecc28b05b5193c28e4bd117/pool/src/pool/submit.rs#L70))

Here's what _that_ function footprint looks like:

```rust
pub fn execute_submit_with_flash_loan(e: &Env, from: &Address, flash_loan: FlashLoan, requests: Vec<Request>) -> Positions;
```

Inside _that_ function, here's what happens:

1. check to make sure the pool contract is not supplied as `from` (panic if so)
2. load the pool state (`Pool::load(e)`)
3. get the user state (`User::load(e, from)`)
4. get the previous number of user positions
5. make sure the pool allows borrows (not "on ice", or whatever)
6. get the amount of reserves in the pool for `flash_loan.asset`
7. calculate the `d_tokens_minted` for the `flash_loan.amount` requested
8. add those liabilities to the user's state for this asset
9. make sure the particular asset reserve allows borrows
10. make sure the particular asset reserve utilization is not above 100
11. "cache" the reserve. where? :shrug: (`pool.cache_reserve(reserve)`)
12. emit a flash loan event
13. build actions from the supplied vector of `Requests`
14. make sure the flash loaned asset is added to `check_max_util` action
15. we check the user's health (`validate_submit`)
16. `TokenClient::new(...)` transfers `flash_loan.amount` reserve tokens from pool's current contract address to `flash_loan.contract`
17. `FlashClient::new(...).exec_op(...)` is executed. **This is what i have to write a contract for!!**
18. AT THIS POINT, the flash loan needs to have been repaid.
19. do whatever `handle_transfer_with_allowance` does, with the actions `handle_transfer_with_allowance(e, &actions, from, from)`
20. store updated info to ledger: `pool.store_cached_reserves(e);` and `from_state.store(e);`
21. return `from_state.positions`

## Notes

### Soroswap testnet

Pool wasm hash: ~~`4b95bbf9caec2c6e00c786f53c5f392c2fcdb8435ac0a862ab5e0645eb65824c`~~
Pool wasm hash: `8e55b12cca11567b88d298e1ed622c7ce97f1f05b5db114ab769116c33d6f2bb`

Factory address: `CDJTMBYKNUGINFQALHDMPLZYNGUV42GPN4B7QOYTWHRC4EE5IYJM6AES`
Router address: `CCMAPXWVZD4USEKDWRYS7DA4Y3D7E2SDMGBFJUCEXTC7VN6CUBGWPFUS`

XLM Address: `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`

wETH Address: `CAZAQB3D7KSLSNOSQKYD2V4JP5V2Y3B4RDJZRLBFCCIXDCTE3WHSY3UE`
Pool Address: `CDZXYZVRTETSEMFQN6VEGHHULQR22ILIBMZYMH2A4XOFMEXIA5UCWQFA`

USDC Address: `CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU`
Pool Address: `CD4PBUEIP5DFIFIFOUYF6IWV4777EW3VJYXBI27JJ6CV73HDJ55MHOHE`

wBTC Address: `CAP5AMC2OHNVREO66DFIN6DHJMPOBAJ2KCDDIMFBR7WWJH5RZBFM3UEI`
Pool Address: `CDMUWD5CXFJH6ZT5ZQM53DR4TENY2T7X2OITIKSTAS7E55HP6N45VUPN`

USDC/wETH Pool: `CCQBU2DO65S26PDNV43NEOWPWVALVVEJTMJ3GRFWFGVIZHJQ7HRPRVQW`

```sh
stellar contract invoke --network testnet --source SDTZ5CCWV7YCQVBBOKPLYEDRWYUCAJ25ISNDRYNXVK65Y5TJWORHD7KB \
--id CDJTMBYKNUGINFQALHDMPLZYNGUV42GPN4B7QOYTWHRC4EE5IYJM6AES \
-- pair_exists \
--token_a CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC \
--token_b CAZAQB3D7KSLSNOSQKYD2V4JP5V2Y3B4RDJZRLBFCCIXDCTE3WHSY3UE
# false

# wETH
stellar contract invoke --network testnet --source SDTZ5CCWV7YCQVBBOKPLYEDRWYUCAJ25ISNDRYNXVK65Y5TJWORHD7KB \
--id CDJTMBYKNUGINFQALHDMPLZYNGUV42GPN4B7QOYTWHRC4EE5IYJM6AES \
-- create_pair \
--token_a CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC \
--token_b CAZAQB3D7KSLSNOSQKYD2V4JP5V2Y3B4RDJZRLBFCCIXDCTE3WHSY3UE
# CDZXYZVRTETSEMFQN6VEGHHULQR22ILIBMZYMH2A4XOFMEXIA5UCWQFA
# wBTC
stellar contract invoke --network testnet --source SDTZ5CCWV7YCQVBBOKPLYEDRWYUCAJ25ISNDRYNXVK65Y5TJWORHD7KB \
--id CDJTMBYKNUGINFQALHDMPLZYNGUV42GPN4B7QOYTWHRC4EE5IYJM6AES \
-- create_pair \
--token_a CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC \
--token_b CAP5AMC2OHNVREO66DFIN6DHJMPOBAJ2KCDDIMFBR7WWJH5RZBFM3UEI
# CDMUWD5CXFJH6ZT5ZQM53DR4TENY2T7X2OITIKSTAS7E55HP6N45VUPN
# USDC
stellar contract invoke --network testnet --source SDTZ5CCWV7YCQVBBOKPLYEDRWYUCAJ25ISNDRYNXVK65Y5TJWORHD7KB \
--id CDJTMBYKNUGINFQALHDMPLZYNGUV42GPN4B7QOYTWHRC4EE5IYJM6AES \
-- create_pair \
--token_a CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC \
--token_b CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU
# CD4PBUEIP5DFIFIFOUYF6IWV4777EW3VJYXBI27JJ6CV73HDJ55MHOHE
# USDC/wETH
stellar contract invoke --network testnet --source SDTZ5CCWV7YCQVBBOKPLYEDRWYUCAJ25ISNDRYNXVK65Y5TJWORHD7KB \
--id CDJTMBYKNUGINFQALHDMPLZYNGUV42GPN4B7QOYTWHRC4EE5IYJM6AES \
-- create_pair \
--token_a CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU \
--token_b CAZAQB3D7KSLSNOSQKYD2V4JP5V2Y3B4RDJZRLBFCCIXDCTE3WHSY3UE
# CCQBU2DO65S26PDNV43NEOWPWVALVVEJTMJ3GRFWFGVIZHJQ7HRPRVQW

# wETH
stellar contract invoke --network testnet --source SDTZ5CCWV7YCQVBBOKPLYEDRWYUCAJ25ISNDRYNXVK65Y5TJWORHD7KB \
--id CCMAPXWVZD4USEKDWRYS7DA4Y3D7E2SDMGBFJUCEXTC7VN6CUBGWPFUS \
-- add_liquidity \
--to GAPHTO5IC574RRLSDWYKT3KLDRSHEVQIYG5ATQVK56A4B43RMYXPD7ZA \
--token_a CAZAQB3D7KSLSNOSQKYD2V4JP5V2Y3B4RDJZRLBFCCIXDCTE3WHSY3UE \
--token_b CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC \
--amount_a_desired 500000000 \
--amount_a_min 500000000 \
--amount_b_desired 4761904761905 \
--amount_b_min 4761904761905 \
--deadline 1756250000
# tx: 83e6bf34b8bc9324368bf4831ea59a181b3bdfc74ea385f8f9ad25a347adc739
# wBTC
stellar contract invoke --network testnet --source SDTZ5CCWV7YCQVBBOKPLYEDRWYUCAJ25ISNDRYNXVK65Y5TJWORHD7KB \
--id CCMAPXWVZD4USEKDWRYS7DA4Y3D7E2SDMGBFJUCEXTC7VN6CUBGWPFUS \
-- add_liquidity \
--to GAPHTO5IC574RRLSDWYKT3KLDRSHEVQIYG5ATQVK56A4B43RMYXPD7ZA \
--token_a CAP5AMC2OHNVREO66DFIN6DHJMPOBAJ2KCDDIMFBR7WWJH5RZBFM3UEI \
--token_b CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC \
--amount_a_desired 50000000 \
--amount_a_min 50000000 \
--amount_b_desired 11904761904762 \
--amount_b_min 11904761904762 \
--deadline 1756250000
# tx: fe3c881db344726f231c6616674b2f96475e0e876095b1f6d25e0ddf79e6854e
# USDC
stellar contract invoke --network testnet --source SDTZ5CCWV7YCQVBBOKPLYEDRWYUCAJ25ISNDRYNXVK65Y5TJWORHD7KB \
--id CCMAPXWVZD4USEKDWRYS7DA4Y3D7E2SDMGBFJUCEXTC7VN6CUBGWPFUS \
-- add_liquidity \
--to GAPHTO5IC574RRLSDWYKT3KLDRSHEVQIYG5ATQVK56A4B43RMYXPD7ZA \
--token_a CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU \
--token_b CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC \
--amount_a_desired 1000000000000 \
--amount_a_min 1000000000000 \
--amount_b_desired 2380952380952 \
--amount_b_min 2380952380952 \
--deadline 1756250000
# tx: f13315929ccfff02a2dce00e1395d3dd4b91c8a7d50a82a33ac0f9abc3bfb2d7
# USDC/wETH
stellar contract invoke --network testnet --source SDTZ5CCWV7YCQVBBOKPLYEDRWYUCAJ25ISNDRYNXVK65Y5TJWORHD7KB \
--id CCMAPXWVZD4USEKDWRYS7DA4Y3D7E2SDMGBFJUCEXTC7VN6CUBGWPFUS \
-- add_liquidity \
--to GAPHTO5IC574RRLSDWYKT3KLDRSHEVQIYG5ATQVK56A4B43RMYXPD7ZA \
--token_a CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU \
--token_b CAZAQB3D7KSLSNOSQKYD2V4JP5V2Y3B4RDJZRLBFCCIXDCTE3WHSY3UE \
--amount_a_desired 4000000000000 \
--amount_a_min 4000000000000 \
--amount_b_desired 1000000000 \
--amount_b_min 1000000000 \
--deadline 1756319862
# tx: 5e715d46b438cd7799c2014c97b02649dc8eead83f60aca6f17ab70cb3111ae8
```

### Test Accounts

Generate a transaction with a `GET` here, by [supplying a public key for userId](https://ewqw4hx7oa.execute-api.us-east-1.amazonaws.com/getAssets?userId=GAPHTO5IC574RRLSDWYKT3KLDRSHEVQIYG5ATQVK56A4B43RMYXPD7ZA).

#### Number 1

Public: GAPHTO5IC574RRLSDWYKT3KLDRSHEVQIYG5ATQVK56A4B43RMYXPD7ZA
Secret: SDTZ5CCWV7YCQVBBOKPLYEDRWYUCAJ25ISNDRYNXVK65Y5TJWORHD7KB

#### Account 1 in Freighter

Public: GANNKSWHUHUW5PFMYLFQWRP24BJJ2NLCRSWFP3HM5QTLERJ2GSVU3U2V

#### Account 2 in Freighter

Public: GAWPVRDZTAGW7FVMH5TCIBB2OFVGZAV3DGUBIUM4IXKV4PM4HU2L2COH

### Test Pools

| Asset     | Built-In AMM                                                     | Soroswap AMM                                             |
| -----     | ---------------------------------------------------------------- | -------------------------------------------------------- |
| USDC      | 056aceec4b3cd92160c98dc41e0a291adb4a8c37541f078e7905fe63911c41cc | CD4PBUEIP5DFIFIFOUYF6IWV4777EW3VJYXBI27JJ6CV73HDJ55MHOHE |
| wETH      | 451a9f468197935da856fa67f0e52a60c05434581bddc93de1a4764fa942deab | CDZXYZVRTETSEMFQN6VEGHHULQR22ILIBMZYMH2A4XOFMEXIA5UCWQFA |
| wBTC      | dd826fed0dbbbad0ad0ed4b0f15e783a4c8166e6eba17dfc2f5f49bd62274cf7 | CDMUWD5CXFJH6ZT5ZQM53DR4TENY2T7X2OITIKSTAS7E55HP6N45VUPN |
| USDC/wETH | n/a                                                              | CCQBU2DO65S26PDNV43NEOWPWVALVVEJTMJ3GRFWFGVIZHJQ7HRPRVQW |

- **USDC** - lp: `056aceec4b3cd92160c98dc41e0a291adb4a8c37541f078e7905fe63911c41cc`, soroswap: `CD4PBUEIP5DFIFIFOUYF6IWV4777EW3VJYXBI27JJ6CV73HDJ55MHOHE`
- **wETH** - lp: `451a9f468197935da856fa67f0e52a60c05434581bddc93de1a4764fa942deab`, soroswap: `CDZXYZVRTETSEMFQN6VEGHHULQR22ILIBMZYMH2A4XOFMEXIA5UCWQFA`
- **wBTC** - lp: `dd826fed0dbbbad0ad0ed4b0f15e783a4c8166e6eba17dfc2f5f49bd62274cf7`, soroswap: `CDMUWD5CXFJH6ZT5ZQM53DR4TENY2T7X2OITIKSTAS7E55HP6N45VUPN`
- **USDC/wETH** - lp: `n/a`, soroswap: `CCQBU2DO65S26PDNV43NEOWPWVALVVEJTMJ3GRFWFGVIZHJQ7HRPRVQW`

### Testing out the router/swaps

manual CLI checks and function invocations

```sh
# Get the help output for the router contract
stellar contract invoke --network testnet --source blendtestnet \
--id CCMAPXWVZD4USEKDWRYS7DA4Y3D7E2SDMGBFJUCEXTC7VN6CUBGWPFUS \
-- --help

# Get the current  reserves for XLM/wETH
stellar contract invoke --network testnet --source blendtestnet \
--id CCMAPXWVZD4USEKDWRYS7DA4Y3D7E2SDMGBFJUCEXTC7VN6CUBGWPFUS \
-- get_reserves \
--factory CDJTMBYKNUGINFQALHDMPLZYNGUV42GPN4B7QOYTWHRC4EE5IYJM6AES \
--token_a CAZAQB3D7KSLSNOSQKYD2V4JP5V2Y3B4RDJZRLBFCCIXDCTE3WHSY3UE \
--token_b CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC
# ["513000000","4641585580488"]

# Get the maximum wETH amount out, swapping 25 XLM
stellar contract invoke --network testnet --source blendtestnet \
--id CCMAPXWVZD4USEKDWRYS7DA4Y3D7E2SDMGBFJUCEXTC7VN6CUBGWPFUS \
-- router_get_amount_out \
--amount_in 250000000 \
--reserve_in 4641585580488 \
--reserve_out 513000000
# 27546 (.0027546 wETH) (soroswap app: .0027546)

# Get the router quote price?
stellar contract invoke --network testnet --source blendtestnet \
--id CCMAPXWVZD4USEKDWRYS7DA4Y3D7E2SDMGBFJUCEXTC7VN6CUBGWPFUS \
-- quote \
--amount_a 250000000 \
--reserve_a 4641585580488 \
--reserve_b 513000000
# 27630

# Get the current  reserves for USDC/wETH
stellar contract invoke --network testnet --source blendtestnet \
--id CCMAPXWVZD4USEKDWRYS7DA4Y3D7E2SDMGBFJUCEXTC7VN6CUBGWPFUS \
-- get_reserves \
--factory CDJTMBYKNUGINFQALHDMPLZYNGUV42GPN4B7QOYTWHRC4EE5IYJM6AES \
--token_a CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU \
--token_b CAZAQB3D7KSLSNOSQKYD2V4JP5V2Y3B4RDJZRLBFCCIXDCTE3WHSY3UE
# ["4000000000000","1000000000"]

# Get the maximum USDC amount out, swapping .0027546 wETH
stellar contract invoke --network testnet --source blendtestnet \
--id CCMAPXWVZD4USEKDWRYS7DA4Y3D7E2SDMGBFJUCEXTC7VN6CUBGWPFUS \
-- router_get_amount_out \
--amount_in 27546 \
--reserve_in 1000000000 \
--reserve_out 4000000000000
# 109848983 (10.9848983 USDC) (soroswap app: 10.9850431)

# Get the current reserves for XLM/USDC
stellar contract invoke --network testnet --source blendtestnet \
--id CCMAPXWVZD4USEKDWRYS7DA4Y3D7E2SDMGBFJUCEXTC7VN6CUBGWPFUS \
-- get_reserves \
--factory CDJTMBYKNUGINFQALHDMPLZYNGUV42GPN4B7QOYTWHRC4EE5IYJM6AES \
--token_a CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU \
--token_b CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC
# ["952155336907","2500952380952"]

# Get the maximum XLM amount out, swapping 10.9848983 USDC
stellar contract invoke --network testnet --source blendtestnet \
--id CCMAPXWVZD4USEKDWRYS7DA4Y3D7E2SDMGBFJUCEXTC7VN6CUBGWPFUS \
-- router_get_amount_out \
--amount_in 109848983 \
--reserve_in 952155336907 \
--reserve_out 2500952380952
# 287633101 (28.7633101 XLM) (soroswap app: 28.7636892)
```

### Testing out the contract

first deployed wasm hash: `bd050dc3cced62d468b3b0f6b782707c4616bc32ce87ef37e2ab6e65f0966edf`
wasm hash (with allowance): `fbeda628a4499ec82f24f7cd848bb46e97bb2f924f5051457a787fa924ed7fdd`
reverted back to the first wasm
deployed new wasm with downloaed iface: `b816fdbb4850a7037b8f6addb6df4fe4727f61066e4e59146288484728481011`
again, max amounts - 1: `a35949bf25099a4f134e8f5bdce4b68b05a0e931dce8bec8377165573dea69bb`
adding test_exec_op function: `a71f041596a3cf0cd836a029f297be96121d0ccefd58e6dd8726af9a9d3d0ca4`
make it output a tuple: `d09d59b7f733d53f8f9c3e742c6c074ba5435afd59a39a66ed21dcf0a74e3a55`
switch around the `get_reserves` tokens: `34d77c20d3b19d3d477fd21e14fbb86340cc9733ba81c1da708f656d9bc7c3fe` (THAT DID IT!)
now fix the real function: `51203624798fc2a22a059ccff83b38b06b4bccf4b337a7232d7784d8699e18bd`
add an event with the contract's balance: `1a1d5e395a6551d85b788e51e245f64a93c279847f39c1d2a24bdc6f3911665f`
actually swap the correct amounts: `536c89d743196188671402cf76c11da4f826e3972bf02054abfbfc66f6420470`
transfer tokens at the end, and give allowance to pool: `dadebe8a0796b617c1126d3c6c4cc8cfd7d2b07d374c6a46977a47032ba9c0fb`
try to sidestep soroswap's transfer() functions `6f42ebfe1b60e71a9537f141fa4f8d5f75a25bc9334fe67fe9e08c2c361e77bb`
take out the final approve, and manually do it beforehand `495b8494e0764fdb3a346ac4a442eeeb12366d5efc3b1ea2c151d3ba0c181cae`

first contract deployed: `CANXGKHWYOEAHC466KRT7U2BWAECK5P3VAJ43BMP6BQJX4PZ5XGFYJDH`

```sh
stellar contract deploy --network testnet --source blendtestnet \
--wasm-hash bd050dc3cced62d468b3b0f6b782707c4616bc32ce87ef37e2ab6e65f0966edf \
-- \
--admin blendtestnet \
--usdc CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU \
--weth CAZAQB3D7KSLSNOSQKYD2V4JP5V2Y3B4RDJZRLBFCCIXDCTE3WHSY3UE \
--native CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC \
--router CCMAPXWVZD4USEKDWRYS7DA4Y3D7E2SDMGBFJUCEXTC7VN6CUBGWPFUS \
--factory CDJTMBYKNUGINFQALHDMPLZYNGUV42GPN4B7QOYTWHRC4EE5IYJM6AES \
--blend_pool CDDG7DLOWSHRYQ2HWGZEZ4UTR7LPTKFFHN3QUCSZEXOWOPARMONX6T65
# CANXGKHWYOEAHC466KRT7U2BWAECK5P3VAJ43BMP6BQJX4PZ5XGFYJDH

# THIS WON'T WORK - `--from` cannot be the flash loan contract
stellar contract invoke --network testnet --source blendtestnet \
--id CDDG7DLOWSHRYQ2HWGZEZ4UTR7LPTKFFHN3QUCSZEXOWOPARMONX6T65 \
-- flash_loan \
--from CANXGKHWYOEAHC466KRT7U2BWAECK5P3VAJ43BMP6BQJX4PZ5XGFYJDH \
--flash_loan '{"amount":"250000000", "asset":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "contract":"CANXGKHWYOEAHC466KRT7U2BWAECK5P3VAJ43BMP6BQJX4PZ5XGFYJDH"}' \
--requests '[{"address":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "amount":"250000000", "request_type":5}]'
# invalid health factor, but all arguments are parsed right

stellar contract invoke --network testnet --source blendtestnet \
--id CDDG7DLOWSHRYQ2HWGZEZ4UTR7LPTKFFHN3QUCSZEXOWOPARMONX6T65 \
-- flash_loan \
--from GAPHTO5IC574RRLSDWYKT3KLDRSHEVQIYG5ATQVK56A4B43RMYXPD7ZA \
--flash_loan '{"amount":"250000000", "asset":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "contract":"CANXGKHWYOEAHC466KRT7U2BWAECK5P3VAJ43BMP6BQJX4PZ5XGFYJDH"}' \
--requests '[{"address":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "amount":"250000000", "request_type":5}]'
# invalid health factor

# try again, after upgrading contract with allowance
stellar contract invoke --network testnet --source blendtestnet \
--id CDDG7DLOWSHRYQ2HWGZEZ4UTR7LPTKFFHN3QUCSZEXOWOPARMONX6T65 \
-- flash_loan \
--from CANXGKHWYOEAHC466KRT7U2BWAECK5P3VAJ43BMP6BQJX4PZ5XGFYJDH \
--flash_loan '{"amount":"250000000", "asset":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "contract":"CANXGKHWYOEAHC466KRT7U2BWAECK5P3VAJ43BMP6BQJX4PZ5XGFYJDH"}' \
--requests '[{"address":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "amount":"250000000", "request_type":5}]'
# invalid health factor

# join the pool with 100xlm
stellar contract invoke --network testnet --source blendtestnet \
--id CDDG7DLOWSHRYQ2HWGZEZ4UTR7LPTKFFHN3QUCSZEXOWOPARMONX6T65 \
-- submit \
--from blendtestnet \
--spender blendtestnet \
--to blendtestnet \
--requests '[{"address":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "amount":"1000000000", "request_type":0}]'
# {"collateral":{},"liabilities":{},"supply":{"0":"999952472"}}

stellar contract invoke --network testnet --source blendtestnet \
--id CDDG7DLOWSHRYQ2HWGZEZ4UTR7LPTKFFHN3QUCSZEXOWOPARMONX6T65 \
-- flash_loan \
--from blendtestnet \
--flash_loan '{"amount":"250000000", "asset":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "contract":"CANXGKHWYOEAHC466KRT7U2BWAECK5P3VAJ43BMP6BQJX4PZ5XGFYJDH"}' \
--requests '[{"address":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "amount":"250000000", "request_type":5}]'

# invalid health factor
stellar contract invoke --network testnet --source blendtestnet \
--id CDDG7DLOWSHRYQ2HWGZEZ4UTR7LPTKFFHN3QUCSZEXOWOPARMONX6T65 \
-- flash_loan \
--from blendtestnet \
--flash_loan '{"amount":"250000000", "asset":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "contract":"CANXGKHWYOEAHC466KRT7U2BWAECK5P3VAJ43BMP6BQJX4PZ5XGFYJDH"}' \
--requests '[{"address":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "amount":"251000000", "request_type":5}]'
# PROGRESS! lots more events emitted, much further along in the call stack
# something about soroswap router contract doesn't have the `get_reserves_with_factory` function...

# let's withdraw from our collateral position, and make sure we still get there.
# (had to run it three times lol)
stellar contract invoke --network testnet --source blendtestnet \
--id CDDG7DLOWSHRYQ2HWGZEZ4UTR7LPTKFFHN3QUCSZEXOWOPARMONX6T65 \
-- get_positions \
--address blendtestnet
# {"collateral":{},"liabilities":{},"supply":{"0":"999952472"}}
stellar contract invoke --network testnet --source blendtestnet \
--id CDDG7DLOWSHRYQ2HWGZEZ4UTR7LPTKFFHN3QUCSZEXOWOPARMONX6T65 \
-- submit \
--from blendtestnet \
--spender blendtestnet \
--to blendtestnet \
--requests '[{"address":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "amount":"2", "request_type":1}]'
# {"collateral":{},"liabilities":{},"supply":{}}

# try the better(?) formed flash loan again
stellar contract invoke --network testnet --source blendtestnet \
--id CDDG7DLOWSHRYQ2HWGZEZ4UTR7LPTKFFHN3QUCSZEXOWOPARMONX6T65 \
-- flash_loan \
--from blendtestnet \
--flash_loan '{"amount":"250000000", "asset":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "contract":"CANXGKHWYOEAHC466KRT7U2BWAECK5P3VAJ43BMP6BQJX4PZ5XGFYJDH"}' \
--requests '[{"address":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "amount":"251000000", "request_type":5}]'
# SWEET! but still 507

# let's see what max_weth is in the contract
stellar contract invoke --network testnet --source blendtestnet \
--id CANXGKHWYOEAHC466KRT7U2BWAECK5P3VAJ43BMP6BQJX4PZ5XGFYJDH \
-- test_exec_op \
--caller blendtestnet \
--amount 250000000 \
--token CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC \
--fee 0
# "1517763471218" (What the fuck!?) ok, so it's got them swapped :think:
# is it outputting them in the _order_ that i pass the arguments? :think: :think:

stellar contract invoke --network testnet --source blendtestnet \
--id CANXGKHWYOEAHC466KRT7U2BWAECK5P3VAJ43BMP6BQJX4PZ5XGFYJDH \
-- test_exec_op \
--caller blendtestnet \
--amount 250000000 \
--token CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC \
--fee 0
# ["4641585580488","513000000","1517763471218"] `return (pool0_weth, pool0_xlm, max_weth);`

# fixed the ordering of assets/reserves and stuff
stellar contract invoke --network testnet --source blendtestnet \
--id CDDG7DLOWSHRYQ2HWGZEZ4UTR7LPTKFFHN3QUCSZEXOWOPARMONX6T65 \
-- flash_loan \
--from blendtestnet \
--flash_loan '{"amount":"250000000", "asset":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "contract":"CANXGKHWYOEAHC466KRT7U2BWAECK5P3VAJ43BMP6BQJX4PZ5XGFYJDH"}' \
--requests '[{"address":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "amount":"251000000", "request_type":5}]'
# NICE! auth invalidaction error now!

# the CLI isn't simulating with non-root-auth or whatever. i've resorted to invoking with `--build-only` and simulating in the lab.
stellar contract invoke --build-only --network testnet --source blendtestnet \
--id CDDG7DLOWSHRYQ2HWGZEZ4UTR7LPTKFFHN3QUCSZEXOWOPARMONX6T65 \
-- flash_loan \
--from blendtestnet \
--flash_loan '{"amount":"250000000", "asset":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "contract":"CANXGKHWYOEAHC466KRT7U2BWAECK5P3VAJ43BMP6BQJX4PZ5XGFYJDH"}' \
--requests '[{"address":"CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", "amount":"250000001", "request_type":5}]'
# HOLY SHIT I GOT IT WORKING!
# Ok, ok, ok... now i just have to get the sorobanData attached to the tx and submitted... :think:
```

### Frontend interactions are a disaster

Submitted through a script, and now i'm getting re-entry errors, because soroswap is using transfer, instead of transfer_from...

tx: <https://stellar.expert/explorer/testnet/tx/1058894122061824>

Ok, we made it **ALL THE WAY** to the end, and then got an anauthorized function call for the `approve` function: [`3013774b415200e697589fdd739ecf65b0b38b0f91bac7f64494a51205944885`](https://stellar.expert/explorer/testnet/tx/1104472315006976)
