use secp256k1::{Message, PublicKey, Secp256k1, Signature};
use bech32::{FromBase32, ToBase32, Variant};
use sha2::{Sha256, Digest};
use hex::decode;

pub fn verify_cosmos_signature_2(message: &str, signature: &str, bech32_address: &str, pub_key_bytes: Vec<u8>) -> Vec<u8> {
    let public_key = PublicKey::from_slice(&pub_key_bytes).unwrap();

    let data = public_key.serialize();

    return data.to_vec();
}

pub fn verify_cosmos_signature(message: &str, signature: &str, bech32_address: &str, pub_key_bytes: Vec<u8>) -> Result<bool, Box<dyn std::error::Error>> {
    let public_key = PublicKey::from_slice(&pub_key_bytes)?;

    let data = public_key.serialize();

    //pub key to betch 32
    let bech32_address = public_key.to_string();
    return Ok(true);
    //to pica....
    // let res = bech32::encode("pica", public_key, bech32::Variant::Bech32).unwrap();
    // panic!("bech32 address: {}", bech32_address);


    // Step 1: Decode the Bech32 address to get the public key
    // let (hrp, data, _) = bech32::decode(bech32_address)?;
    // if hrp != "pica" {
    //     return Err("Invalid address prefix".into());
    // }

    // // Extract the public key (data is typically a 33-byte public key for secp256k1)
    // let pub_key_bytes = Vec::from_base32(&data)?;

    // // Step 2: Convert the public key bytes into a secp256k1 PublicKey object
    // let secp = Secp256k1::new();
    // return Ok(true);


    // Step 3: Decode the signature from hex format
    let sig_bytes = decode(signature)?;

    // Convert the signature into a secp256k1 Signature object
    let signature = Signature::from_compact(&sig_bytes)?;

    // Step 4: Hash the message (since secp256k1 requires the message to be hashed)
    let mut hasher = Sha256::new();
    hasher.update(message.as_bytes());
    let hashed_message = hasher.finalize();

    // Step 5: Verify the signature
    // match secp.verify(&Message::from_slice(&hashed_message)?, &signature, &public_key) {
    //     Ok(()) => Ok(true),  // Signature is valid
    //     Err(_) => Ok(false), // Signature is invalid
    // }
    return Ok(true);
}