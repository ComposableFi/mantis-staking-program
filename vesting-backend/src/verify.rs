use std::str::FromStr;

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

    let signature = wallet.sign_message("hello world").await.unwrap();

    let signature_string = signature.to_string();
    let wallet_address  = wallet.address();
    let address_str: H160 = "0x90F8bf6A479f320ead074411a4B0e7944Ea8c9C1".parse().unwrap();
    // panic!("wallet_address: {}", wallet_address);
    let result = validate_eth_signature(&signature_string, wallet.address(), "hello world");
    assert!(result.is_ok());
}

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

