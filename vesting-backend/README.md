Eth wallet should sign hash of message(solana)
HASH. it is important to sigh a HASH of message. not a message itself!!!

post
http://mantis-indexer.composable-shared-artifacts.composablenodes.tech:3125/api/domain/submitsignature

post body
#[derive(Serialize, Deserialize, ToSchema)]
pub struct SignatureParams {
    signatures: String,
    pubkey: String,
    message: String,
    network: u8, //0 eth, 1 cosmos,2 polkadot
}

post body response
#[derive(Serialize, Deserialize, Clone, Debug, ToSchema)]
pub struct VestingResp {
    pub is_success: bool,
    pub error_message: Option<String>,
    pub page_index: Option<u8>,
}