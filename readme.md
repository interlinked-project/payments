# Payments

Takes payments and records who has paid, on a public ledger, with no money
held by anyone and no one named. It does not know what is sold.

It is early work, tried on testnet only and not audited.

| Contract | Does | Money |
|---|---|---|
| `pay-contract` | the buyer's payment goes straight to each party by a split, and a receipt is written | USDC, EURC |
| `purchases-contract` | records that a buyer has paid, however they paid, and whether that still counts | none |

`pay` has no admin and no upgrade, and only buyers and sellers act on it.
Neither contract calls the other: after a wallet sale, check the receipt and
then record the purchase.

## Purchases

1. A buyer gets a random **code** and keeps it.
2. After checking the payment, an **operator** writes the code's fingerprint to
   the contract.
3. Later the buyer shows the code, and the program that sells asks whether the
   purchase is still active before it gives anything out.

```go
paid, err := operator.Active(ctx, code)
```

Each record is a fingerprint, a version and a status (active, cancelled or
used). Anyone can count the records and see which operator wrote each one and
when.

Who the operators are is asked of one other contract, set at deploy: any that
answers `is_operator(address)`, such as a
[cms](https://github.com/interlinked-project/cms) contract. Whoever controls
that list controls who may write. An operator can record a purchase nobody
paid for, so appoint only those you trust. Anyone who has a code can use it.

## Layout

| Folder | What |
|---|---|
| `pay-contract` | the payment contract (Rust, Soroban) |
| `purchases-contract` | the purchases contract (Rust, Soroban) |
| `modules/client/purchases` | record, cancel, check |
| `modules/service/purchases` | shared types and codes |
| `modules/service/purchases/soroban` | the purchases contract on Stellar |

## Licence

[Apache-2.0](LICENSE).
