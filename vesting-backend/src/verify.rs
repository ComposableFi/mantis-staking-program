use std::{panic, str::FromStr};

use ethers::{signers::{LocalWallet, Signer}, types::{Signature, SignatureError, TransactionRequest}};
use sp_core::H160;

use sp_core::{
    crypto::{Pair, Public},
    sr25519::{Pair as Sr25519Pair, Public as Sr25519Public, Signature as Sr25519Signature},
};
use sp_runtime::traits::Verify;

pub fn validate_eth_signature(s: &str, wallet: H160, message: &str) -> Result<(), SignatureError>{
    let signature = Signature::from_str(s).unwrap();
    let result = signature.verify(message, wallet);
    result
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

#[tokio::test]
pub async fn eth_signature() {

    // instantiate the wallet
    let wallet = "dcf2cbdd171a21c480aa7f53d77f31bb102282b3ff099c78e3118b37348c72f7"
    .parse::<LocalWallet>().unwrap();

    let signature = wallet.sign_message("hello world").await.unwrap();

    let signature_string = signature.to_string();
    // panic!("Signature: {}", signature_string);
    use std::str::FromStr;
    let signature = Signature::from_str(&signature_string).unwrap();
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

