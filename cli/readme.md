cargo run -- --mint Mant1sZcb8x2YMZe7RdqSfStCj4YxjmQByNKyHpLJK9 \
  --staking A7rDhNV2tVn5gS7g3yWeZAFpsixKXmRdjqHtLXLnYy41 \
  --rpc-url "https://mainnet.helius-rpc.com/?api-key=40963904-fc44-47f3-bed3-f01a0047f70a" \
  --keypair-path /Users/mykyta/development/composable/mantis-staking-program/solana/merkle-tree/test_fixtures/solana_staking_with_vesting.json \
  new-distributor \
  --clawback-receiver-token-account PYsq43ovMAvj3yuiF7jgfcfbCgASapELHKAQPDS6WfU \
  --start-vesting-ts 1739281290 \
  --end-vesting-ts 1746970200 \
  --merkle-tree-path /Users/mykyta/development/composable/mantis-staking-program/solana/merkle-tree/test_fixtures/solana_staking_with_vesting.csv \
  --clawback-start-ts 1747056600