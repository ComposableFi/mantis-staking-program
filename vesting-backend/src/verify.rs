use std::{panic, str::FromStr};

use cosmos_sdk_proto::tendermint::crypto::public_key;
use ethers::{signers::{LocalWallet, Signer}, types::{Signature, SignatureError, TransactionRequest}};
use sp_core::H160;

use sp_core::{
    crypto::{Pair, Public},
    sr25519::{Pair as Sr25519Pair, Public as Sr25519Public, Signature as Sr25519Signature},
    ed25519::{Pair as Ed25519Pair, Public as Ed25519Public, Signature as Ed25519Signature},
    ecdsa::{Pair as EcdsaPair, Public as EcdsaPublic, Signature as EcdsaSignature},
};
use sp_runtime::traits::Verify;

pub fn validate_eth_signature(s: &str, wallet: H160, message: &str) -> Result<(), SignatureError>{
    let signature = Signature::from_str(s).unwrap();
    let result = signature.verify(message, wallet);
    result
}

pub fn get_signed_message(message: String) -> String{
    let x = format!("{}{}{}","\x19Ethereum Signed Message:\n",message.len(),message);
    return x;
}

#[tokio::test]
pub async fn x() {
    let x = [
        254,
        132,
        94,
        72,
        186,
        171,
        172,
        118,
        233,
        164,
        187,
        97,
        67,
        182,
        131,
        102,
        211,
        55,
        84,
        102,
        126,
        71,
        42,
        86,
        224,
        7,
        60,
        54,
        207,
        231,
        61,
        44,
        63,
        26,
        182,
        2,
        50,
        26,
        37,
        32,
        27,
        42,
        223,
        43,
        38,
        200,
        153,
        66,
        28,
        77,
        12,
        68,
        111,
        207,
        138,
        158,
        23,
        120,
        2,
        204,
        231,
        183,
        160,
        138
    ];
    let signatures = x.to_vec();
    let message = [
        60,
        66,
        121,
        116,
        101,
        115,
        62,
        49,
        114,
        121,
        122,
        105,
        90,
        98,
        70,
        81,
        87,
        52,
        102,
        99,
        87,
        99,
        107,
        57,
        119,
        87,
        52,
        118,
        85,
        52,
        75,
        68,
        52,
        113,
        120,
        80,
        72,
        75,
        104,
        109,
        65,
        104,
        116,
        54,
        112,
        88,
        80,
        70,
        87,
        111,
        60,
        47,
        66,
        121,
        116,
        101,
        115,
        62
    ];
    let messages = message.to_vec();
    let r = verify_polkadot_signature(&messages, &signatures, "5FejP8iK8GEj2YmmvtXj77gh9AHQosrVTuZXmEj4g2LNa7kn");
    assert_eq!(r, true);
}

pub fn verify_polkadot_signature(
    message: &[u8],
    signature: &[u8],
    public_key: &str,
) -> bool {
    use std::str::FromStr;
    // Convert the signature from bytes to the correct type
    let signature = Sr25519Signature::from_slice(signature);
    if signature.is_none() {
        return false;
    }
    let signature = signature.unwrap();

    // Convert the public key from bytes to the correct type
    let public_key = Sr25519Public::from_str(public_key);
    if public_key.is_err() {
        return false;
    }
    let public_key = public_key.unwrap();

    // Verify the signature
    signature.verify(message, &public_key)
}
pub fn verify_polkadot_signature_ed25519(
    message: &[u8],
    signature: &[u8],
    public_key: &str,
) -> bool {
    use std::str::FromStr;
    // Convert the signature from bytes to the correct type
    let signature = Ed25519Signature::from_slice(signature);
    if signature.is_none() {
        return false;
    }
    let signature = signature.unwrap();

    // Convert the public key from bytes to the correct type
    let public_key = Ed25519Public::from_str(public_key);
    if public_key.is_err() {
        return false;
    }
    let public_key = public_key.unwrap();

    // Verify the signature
    signature.verify(message, &public_key)
}

use cosmwasm_crypto::secp256k1_verify;
use cosmwasm_std::Binary;

/// Verifies a secp256k1 signature
pub fn verify_cosmos_signature(message: &[u8], signature: &[u8], public_key: &[u8]) -> bool {
    secp256k1_verify(message, signature, public_key).unwrap_or(false)
}

fn verify_signature_cosmos_string(message: &[u8], signature: &str, public_key: &str) -> bool {
    let sig_bytes = hex::decode(signature);
    let pub_bytes = hex::decode(public_key);
    if sig_bytes.is_err() || pub_bytes.is_err() {
        return false;
    }
    verify_cosmos_signature(message, &sig_bytes.unwrap(), &pub_bytes.unwrap())
}

#[tokio::test]
pub async fn cosmos_signature() {
    use sha2::{Digest, Sha256};
    let message = "CRQCtdfGrNp4KfMGQfmfQWPi66bPa57F4t47NeriSoRf";
    let signature = "G5I9Sf3/v5Zy/Sa97p2Y129lAYvevTboOFUMk2RhH2JPFWPVtr/t2httLyfG2o7l95p7Y+x1U/BIBpiVsrUB+A==";
    let public_key = "pica17crtp4ud2a2rsqxwccsy7def9553ydvjhruj0p";
    let message_hash = Sha256::digest(message);
    let valid = secp256k1_verify(&message_hash, &signature.as_bytes(), &public_key.as_bytes()).unwrap();
    assert_eq!(valid, true);
}

// pub fn verify_polkadot_signature_ecdsa(
//     message: &[u8],
//     signature: &[u8],
//     public_key: &str,
// ) -> bool {
//     use std::str::FromStr;
//     // Convert the signature from bytes to the correct type
//     let signature = EcdsaSignature::from_slice(signature);
//     if signature.is_none() {
//         return false;
//     }
//     let signature = signature.unwrap();

//     // Convert the public key from bytes to the correct type
//     let public_key = EcdsaPublic::from(public_key);
//     if public_key.is_err() {
//         return false;
//     }
//     let public_key = public_key.unwrap();

//     // Verify the signature
//     signature.verify(message, &public_key)
// }

#[tokio::test]
pub async fn eth_signature() {

    // instantiate the wallet
    let wallet = "dcf2cbdd171a21c480aa7f53d77f31bb102282b3ff099c78e3118b37348c72f7"
    .parse::<LocalWallet>().unwrap();

    let signature = wallet.sign_message("hello world").await.unwrap();

    let signature_string = signature.to_string();
    // panic!("Signature: {}", signature_string);
    // panic!("Signature: {}", signature_string);
    let signature = Signature::from_str("6dd8585ea6e55c6554cbbf7a946c6415de9bd834d0a8862b011d5688cb5dcdb83b108cf88dfda098e7616e0ceb2b3a058ce3b7c4aa3b08295d62b13a8cdf674f1c").unwrap();
    let wallet = wallet.address();
    signature.verify("hello world", wallet).unwrap();
}

#[tokio::test]
pub async fn eth_signature_valid() {

    // instantiate the wallet
    let wallet = "dcf2cbdd171a21c480aa7f53d77f31bb102282b3ff099c78e3118b37348c72f7"
    .parse::<LocalWallet>().unwrap();

    let signature = wallet.sign_message("1ryziZbFQW4fcWck9wW4vU4KD4qxPHKhmAht6pXPFWo").await.unwrap();

    let signature_string = signature.to_string();
    // let wallet_address  = wallet.address();
    // let address_str: H160 = "0x90F8bf6A479f320ead074411a4B0e7944Ea8c9C1".parse().unwrap();
    // panic!("wallet_address: {}", wallet_address);
    // panic!("signature_string: {}", signature_string);
    let result = validate_eth_signature(&signature_string, wallet.address(), "1ryziZbFQW4fcWck9wW4vU4KD4qxPHKhmAht6pXPFWo");
    assert!(result.is_ok());
}

// #[tokio::test]
// pub async fn eth_signature_valid_from_ui() {
//     let address_str: H160 = "0xe631a157FE9ab2d460C54eb13f2977D0aCB054D3".parse().unwrap();
//     // panic!("wallet_address: {}", wallet_address);
//     1b475852fe0231623383b056f6d015fcd89b9f9a837eddb2d6d1295cbd1455f815d9062492c5aa2742eb25968d9c9742aadb249d86bfa95ae3c4fb7e4cf926051b
//     6dd8585ea6e55c6554cbbf7a946c6415de9bd834d0a8862b011d5688cb5dcdb83b108cf88dfda098e7616e0ceb2b3a058ce3b7c4aa3b08295d62b13a8cdf674f1c
//     let result = validate_eth_signature(&"1b475852fe0231623383b056f6d015fcd89b9f9a837eddb2d6d1295cbd1455f815d9062492c5aa2742eb25968d9c9742aadb249d86bfa95ae3c4fb7e4cf926051b", address_str, "1ryziZbFQW4fcWck9wW4vU4KD4qxPHKhmAht6pXPFWo");
//     assert!(result.is_ok());
// }

#[tokio::test]
pub async fn eth_signature_invalid() {

    // instantiate the wallet
    let wallet = "dcf2cbdd171a21c480aa7f53d77f31bb102282b3ff099c78e3118b37348c72f7"
    .parse::<LocalWallet>().unwrap();

    let signature = wallet.sign_message("hello world").await.unwrap();

    let signature_string = signature.to_string();
    let result = validate_eth_signature(&signature_string, wallet.address(), "Invalid message");
    assert!(result.is_err());
}

#[tokio::test]
pub async fn eth_signature_x() {
    let address_str: H160 = "0x302e37fb22e1fbed26bd7d71b48dd4f3da4cea73".parse().unwrap();
    // sign("1ryziZbFQW4fcWck9wW4vU4KD4qxPHKhmAht6pXPFWo".to_string());
    let result = validate_eth_signature("0x6a4c714677ce6ce20f32674e73830b7dcda34fdb9e212b25f68da73978743f8c56668479387c0ab8fe6c3ebd72975eb6ca75f3010bdf49e926baefd2f90b014f1c", address_str, "1ryziZbFQW4fcWck9wW4vU4KD4qxPHKhmAht6pXPFWo");
    assert!(result.is_err());
}

#[tokio::test]
pub async fn eth_signature_x2() {
    let address_str: H160 = "0x46762bdE09C1a1c566c3efD959368455Bf20c354".parse().unwrap();
    // sign("1ryziZbFQW4fcWck9wW4vU4KD4qxPHKhmAht6pXPFWo".to_string());
    let message = get_signed_message("ELV4LTeSYq79fuz6Q4V5Jog4PJBgueYbfVcRjgEqfrgg".to_string());
    let result = validate_eth_signature("0x468e50d815c157b0ed827d2dedec7d31c0bfffe2f9e7845317d1d6a8171cd1c82ab0183b7f8c0cc217c66c8ada2e3209ce70a97b2b926aa3472d810c85e158cf1c", address_str, &message);
    assert!(result.is_ok());
}

