use std::str::FromStr;

use ethers::{signers::{LocalWallet, Signer}, types::{Signature, SignatureError, TransactionRequest}};
use sp_core::H160;

pub fn validate_eth_signature(s: &str, wallet: H160, message: &str) -> Result<(), SignatureError>{
    let signature = Signature::from_str(s).unwrap();
    let result = signature.verify(message, wallet);
    result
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

