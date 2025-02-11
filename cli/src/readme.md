cargo run -- --mint Mant1sZcb8x2YMZe7RdqSfStCj4YxjmQByNKyHpLJK9 \
  --staking A7rDhNV2tVn5gS7g3yWeZAFpsixKXmRdjqHtLXLnYy41 \
  --rpc-url "https://cosmopolitanism-saltwort-wclzzpyvrk-dedicated.helius-rpc.com/?api-key=21ddfc65-32a5-4870-9654-078d9cfd75db" \
  --keypair-path /Users/mykyta/development/composable/mantis-staking-program/solana/merkle-tree/test_fixtures/solana_staking_with_vesting.json \
  new-distributor \
  --clawback-receiver-token-account PYsq43ovMAvj3yuiF7jgfcfbCgASapELHKAQPDS6WfU \
  --start-vesting-ts 1739280600 \
  --end-vesting-ts 1746970200 \
  --merkle-tree-path /Users/mykyta/development/composable/mantis-staking-program/solana/merkle-tree/test_fixtures/solana_staking_with_vesting.csv \
  --clawback-start-ts 1747056600