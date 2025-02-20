use std::{panic, str::FromStr};

use cosmos_sdk_proto::tendermint::crypto::public_key;
use ethers::{signers::{LocalWallet, Signer}, types::{Signature, SignatureError, TransactionRequest}};
use serde::Serialize;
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

use cosmwasm_crypto::{secp256k1_verify, secp256k1_recover_pubkey};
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

pub fn cosmos_verify_keplr_sign(cosmos_address_with_prefix: String, pubkey: String, signature: String, message: String) -> bool{
    let signature = verify_keplr_sign::Signature{
        pub_key: verify_keplr_sign::PublicKey {
            sig_type: String::from("tendermint/PubKeySecp256k1"),
            sig_value: pubkey.clone(),
        },
        signature: signature.clone()
    };

    return verify_keplr_sign::verify_arbitrary(cosmos_address_with_prefix.as_str(), pubkey.as_str(), message.as_bytes(), &signature);
}

#[tokio::test]
pub async fn cosmos_signature() {
    let account_address = "cosmos17crtp4ud2a2rsqxwccsy7def9553ydvjvllhtx";
    let pubkey = "AzMqih2aORv7HGt9oQN+R+Pdr9a6MY4KEhytss1PAGsE";
    let signature = verify_keplr_sign::Signature{
        pub_key: verify_keplr_sign::PublicKey {
            sig_type: String::from("tendermint/PubKeySecp256k1"),
            sig_value: String::from("AzMqih2aORv7HGt9oQN+R+Pdr9a6MY4KEhytss1PAGsE"),
        },
        signature: String::from("83WJ08gbGcWSu2Uc+3R9AKImDGKH5SBGdZBRdiJu4NE21Ckw2qJ+xHH1GenWa5EBYKxQKYZyRm/UPger0blGhw==")
    };
    let messsage = "1ryziZbFQW4fcWck9wW4vU4KD4qxPHKhmAht6pXPFWo";

    let result = cosmos_verify_keplr_sign(account_address.to_string(), pubkey.to_string(), signature.signature, messsage.to_string());
    panic!("result {}", result);


    let is_signature_ok = verify_keplr_sign::verify_arbitrary(account_address, pubkey, messsage.as_bytes(), &signature);
    panic!("is_signature_ok {}", is_signature_ok);

    // crate::cosmrs_verify_1::cosmrs_verify_1_fn();

    // return;

    // crate::cosmrs_verify::verify();

    // let encoded_address = "centauri17ak6lczt2c4gxja432enf870lv8y99qvs84g9k";
	// println!("start: {}", encoded_address);
	// let (hrp, data, v) = bech32::decode(encoded_address).unwrap();
	// println!("Decoded Variant: {:?}", v);
	// assert!(v == bech32::Variant::Bech32);

	// println!("Decoded HRP: {}", hrp);
	// println!("Decoded Data: {:?}", data);
	// println!("Decoded Data len: {:?}", data.len());
	// let mut decoded_data = Vec::new();
	// for byte in data.clone() {
	// 	decoded_data.push(u8::try_from(byte).unwrap());
	// }
	// print!("Decoded Data: {:?}\n", decoded_data.clone());
	// let res = bech32::encode(&hrp, data.clone(), bech32::Variant::Bech32).unwrap();
	// print!("Encided back Data: {:?}\n", res);
	// assert_eq!(encoded_address, res);

    use sha2::{Digest, Sha256};
    
    let cosmos_address = "cosmos17crtp4ud2a2rsqxwccsy7def9553ydvjvllhtx"; // Replace with your address
    let cosmos_address = "cosmos17crtp4ud2a2rsqxwccsy7def9553ydvjvllhtx"; // Replace with your address

    let message = "HPboPZrTQxX9YCRRH6Bv8SR7KekAzzKRVPFE5rzRHjcY";
    let signature = "u08PVC5ZPu9Y5AnswyidZAEtgS0Dy0RZM9UaICcuboV+77o2VRC17Hxo2MnhIAbJX4dfUZquwhrNbUS1L8ISBw==";
    let public_key = "cosmos17crtp4ud2a2rsqxwccsy7def9553ydvjvllhtx";
    let signature = base64::decode(signature).expect("failed to decode signature");
    let message_hash = Sha256::digest(message);

    let public_key = secp256k1_recover_pubkey(&message_hash, &signature, 0).unwrap();
    let sss = public_key.clone();
    


    let public_key = account_id_pub(public_key.clone());
    crate::cosmrs_verify_1::cosmrs_verify_1_fn(public_key.clone().as_ref());

    use cosmrs::AccountId;
    let account = AccountId::new("cosmos", public_key.clone().as_ref()).unwrap();
    let account = AccountId::from_str(cosmos_address).unwrap();
    panic!("account: {:?}", account.clone());

    assert_eq!(public_key.len(), 33, "Public key must be 33 bytes in compressed format");

    let data1 = public_key.to_base32();
    // panic!("public {:?}", public_key.clone());
    // panic!("len: {:?}", public_key.len());

    let x = crate::try_verify_cosmos_signature::verify_cosmos_signature_2(message, "G5I9Sf3/v5Zy/Sa97p2Y129lAYvevTboOFUMk2RhH2JPFWPVtr/t2httLyfG2o7l95p7Y+x1U/BIBpiVsrUB+A==", "", public_key.clone());

    // Convert the public key to a byte array
    let pub_key_bytes = x;

    // Here, we're using the `pica` prefix for this example
    let prefix = "pica";  // Change to the desired network prefix
    let mut address_data = vec![0u8]; // Start with the version byte (0 for mainnet addresses)

    // The public key is usually 33 bytes long, we take the first 33 bytes
    // address_data.extend_from_slice(&pub_key_bytes[1..34]);  // Exclude the first byte for secp256k1

    crate::decoded::convert_decoded(sss);

    // Now encode this into Bech32 format
    let bech32_address = bech32::encode(prefix, pub_key_bytes.to_base32(), bech32::Variant::Bech32m).unwrap();
    panic!("bech32_address: {:?}", bech32_address);



    let result = crate::try_verify_cosmos_signature::verify_cosmos_signature(message, "G5I9Sf3/v5Zy/Sa97p2Y129lAYvevTboOFUMk2RhH2JPFWPVtr/t2httLyfG2o7l95p7Y+x1U/BIBpiVsrUB+A==", "", public_key.clone()).unwrap();
    

    let name = "pica";
	// let data1: Vec<bech32::u5> = public_key.clone()
	// 	.into_iter()
	// 	.map(|byte| bech32::u5::try_from_u8(byte).unwrap())
	// 	.collect::<Vec<bech32::u5>>();
	println!("data1 : {:?}", data1.clone());
	// println!("data : {:?}", data.clone());
	let name = String::from_utf8(name.into()).unwrap();
	let res = bech32::encode(&name, data1.clone(), bech32::Variant::Bech32).unwrap();
	panic!("res: {:?}", res);
	


    use bech32::{decode, FromBase32};
    // Decode Bech32 address
    match decode(&cosmos_address) {
        Ok((hrp, data, variant)) => {
            // Ensure the HRP matches "cosmos" or another valid Cosmos-based chain
            if hrp != "pica" {
                println!("Error: Unexpected HRP '{}', expected 'cosmos'.", hrp);
                return;
            }

            // // Ensure it's a valid Bech32 encoding (not Bech32m)
            // if variant != Variant::Bech32 {
            //     println!("Error: Unexpected Bech32 variant.");
            //     return;
            // }

            match Vec::from_base32(&data) {
                Ok(bytes) => {
                    println!("Human-readable part (HRP): {}", hrp);
                    panic!("bytes: {:?}", bytes.clone());
                    // println!("bytes: {:?}", bytes.clone());
                    // println!("Raw address bytes (Public Key Hash): {}", hex::encode(bytes.clone()));
                    // let valid = secp256k1_verify(&message_hash, &signature, bytes.as_ref()).unwrap();
                }
                Err(e) => println!("Error converting from base32: {}", e),
            }
        }
        Err(e) => println!("Error decoding Bech32 address: {}", e),
    }

    // let pubkey_hex = "034f04181eeba35391b858633a765c4a0c189697b40d216354d50890d350c70290";
    // let pubkey_bytes = hex::decode(pubkey_hex).expect("Invalid hex");

    

    let valid = secp256k1_verify(&message_hash, &signature, &public_key.as_ref()).unwrap();
    assert!(valid);
    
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




use bech32::{ToBase32, Variant};
use bip32::{XPrv as ExtendedPrivateKey, XPub as ExtendedPublicKey};
use tendermint::account::Id as AccountId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyEntry {
	/// Public key
	pub public_key: ExtendedPublicKey,
	/// Account Bech32 format
	pub account: String,
	/// Address
	pub address: Vec<u8>,
}

impl KeyEntry {
	pub fn new(
		public_key: ExtendedPublicKey,
		private_key: ExtendedPrivateKey,
		account: String,
		address: Vec<u8>,
	) -> Self {
		Self { public_key, account, address }
	}
}

// fn account_id(s: KeyEntry) -> String {
// 		let address = hex::encode(s.address);
// 		let account = AccountId::from_str(address.as_str())
// 			.unwrap();
// 		let bech32 =
// 			bech32::encode("pica", account.to_base32(), Variant::Bech32)
// 				.unwrap();
// 		bech32
// 			.parse()
// 			.map_err(|e| Error::from(format!("Could not parse account id {e}")))
// 			.unwrap()
//         return bech32;
// }

fn account_id_pub(s: Vec<u8>) -> Vec<u8> {
    // panic!("s: {:?}", s);
    let s = tendermint::public_key::PublicKey::from_raw_secp256k1(&s[..]).unwrap();
    // let ss = s.to_bech32("pica");
    // panic!("ss: {:?}", ss);
    let x = s.to_bytes();
    
    // panic!("{}", s.to_bech32(""));

    let prefix = "pica";

    // Bech32 encode the public key (already in compressed form)
    // let bech32_string = bech32::encode(prefix, x, bech32::Variant::Bech32).expect("Failed to encode to Bech32");
    // panic!("s: {:?}", );
    // println!("s: {:?}", s.to_bytes());
    return x;
    // let address = hex::encode(s);
    // let account = AccountId::from_str(address.as_str())
    //     .unwrap();
    // let bech32 =
    //     bech32::encode("pica", account.to_base32(), Variant::Bech32)
    //         .unwrap();

    // return "".to_string();

    // bech32
    // 	.parse()
    // 	.map_err(|e| Error::from(format!("Could not parse account id {e}")))
    // 	.unwrap()
    // return bech32;
}

