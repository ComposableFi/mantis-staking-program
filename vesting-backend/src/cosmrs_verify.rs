use bech32::{decode, FromBase32};
use secp256k1::{Secp256k1, PublicKey};
use sha2::{Digest, Sha256};

pub fn verify()  {
    // Your Bech32 encoded Cosmos address
    let cosmos_address = "cosmos17crtp4ud2a2rsqxwccsy7def9553ydvjvllhtx";

    let message = "HPboPZrTQxX9YCRRH6Bv8SR7KekAzzKRVPFE5rzRHjcY";
    let signature = "u08PVC5ZPu9Y5AnswyidZAEtgS0Dy0RZM9UaICcuboV+77o2VRC17Hxo2MnhIAbJX4dfUZquwhrNbUS1L8ISBw==";
    let public_key = "cosmos17crtp4ud2a2rsqxwccsy7def9553ydvjvllhtx";
    let signature = base64::decode(signature).expect("failed to decode signature").as_slice().try_into().expect("Wrong length");
    let message_hash = Sha256::digest(message).as_slice().try_into().expect("Wrong length");
    

    // Decode the Bech32 address
    let (hrp, data, _) = decode(cosmos_address).unwrap();
    let public_key_data = Vec::<u8>::from_base32(&data).unwrap();

    // Note: The Cosmos address might include additional data or checksums. 
    // Here, we assume the first 33 bytes (1 byte for prefix, 32 for key) are the compressed public key.
    let mut compressed_key = [0u8; 33];
    compressed_key[1..21].copy_from_slice(&public_key_data);

    // Convert to secp256k1's PublicKey type
    let secp = Secp256k1::new();
    let public_key = PublicKey::from_slice(&compressed_key).unwrap();

    // // Now you can use this public key for verification
    // let message_hash = [0u8; 32]; // example hash
    // let signature = [0u8; 64]; // example signature

    let valid = secp256k1_verify(&message_hash, &signature, &public_key).unwrap();
    println!("Signature valid: {}", valid);

}

// Note: This function isn't defined by default in the secp256k1 crate, you might need to implement it or use a different method 
// from the crate to verify signatures. Here's a basic implementation for illustration:
fn secp256k1_verify(message_hash: &[u8; 32], signature: &[u8; 64], public_key: &PublicKey) -> Result<bool, secp256k1::Error> {
    let secp = Secp256k1::verification_only();
    let sig = secp256k1::Signature::from_compact(signature)?;
    Ok(secp.verify(&secp256k1::Message::from_slice(message_hash)?, &sig, public_key).is_ok())
}