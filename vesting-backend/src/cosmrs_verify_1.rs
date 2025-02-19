use std::panic;

use sha2::{Sha256, Digest};
use ripemd::{Ripemd160, Digest as RipemdDigest};
use bech32::{ToBase32, Variant};
use secp256k1::{PublicKey, Secp256k1};

pub fn cosmrs_verify_1_fn(bytes: &[u8]) {

    // use cosmrs::AccountId;
    // AccountId::new("cosmos", &[0u8; 20]);

    let key = k256::ecdsa::VerifyingKey::from_sec1_bytes(bytes).unwrap();
    let keys_bytes = &key.to_bytes().to_vec()[..];
    let sha256 = sha2::Sha256::digest(keys_bytes);
    let public_key_hash: [u8; 20] = Ripemd160::digest(sha256).into();
    let account = bech32::encode(
        &"cosmos".to_string(),
        public_key_hash.to_base32(),
        bech32::Variant::Bech32,
    )
    .unwrap();
    panic!("cosmos address: {}", account);
    return;
    // Example public key in compressed form (33 bytes)
    let public_key_bytes = hex::decode("02c6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5").unwrap();
    
    // Convert bytes to PublicKey
    let secp = Secp256k1::new();
    let public_key = PublicKey::from_slice(&public_key_bytes).unwrap();

    // SHA-256 hash of the public key
    let mut sha256 = Sha256::new();
    sha256.update(public_key.serialize());
    let hash = sha256.finalize();

    // RIPEMD-160 on SHA-256 hash
    let mut ripemd160 = Ripemd160::new();
    ripemd160.update(hash);
    let ripemd160_result = ripemd160.finalize();

    // Generate checksum
    let mut checksum_sha1 = Sha256::new();
    checksum_sha1.update(&ripemd160_result);
    let checksum_sha1_result = checksum_sha1.finalize();

    let mut checksum_sha2 = Sha256::new();
    checksum_sha2.update(checksum_sha1_result);
    let checksum = checksum_sha2.finalize();

    // Concatenate RIPEMD-160 result with first 4 bytes of checksum
    let mut address_bytes = ripemd160_result.to_vec();
    address_bytes.extend_from_slice(&checksum[0..4]);

    // Encode to Bech32 format
    let encoded = bech32::encode("cosmos", address_bytes.to_base32(), Variant::Bech32).unwrap();

    println!("Cosmos Address: {}", encoded);
    panic!("cosmos address: {}", encoded);
}

fn account_id_pub(s: Vec<u8>) -> Vec<u8> {
    let s = tendermint::public_key::PublicKey::from_raw_secp256k1(&s[..]).unwrap();
    let x = s.to_bytes();
    return x;
    
}