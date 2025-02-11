mod verify;
mod solana_request;

use std::{f64::consts::E, str::FromStr};

use cosmrs::tendermint::signature;
use solana_sdk::pubkey::Pubkey;
use sp_core::H160;
use verify::{get_signed_message, validate_eth_signature};
use solana_request::add_new_vesting_plan_on_solana_mantis;

use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use utoipa_swagger_ui::SwaggerUi;
use utoipa::{
    openapi::security::{ApiKey, ApiKeyValue, SecurityScheme},
    Modify, OpenApi,
};

#[derive(Serialize, Deserialize, ToSchema)]
pub struct SignatureParams {
    signatures: String,
    pubkey: String,
    message: String,
    network: u8, //0 eth, 1 cosmos,2 polkadot
}

#[derive(Serialize, Deserialize, Clone, Debug, ToSchema)]
pub struct VestingResp {
    pub is_success: bool,
    pub error_message: Option<String>,
    pub page_index: Option<u8>,
    pub amount_unlocked: u64, 
    pub amount_locked: u64,
}

//post method to store new CmcSymbols
#[utoipa::path(
    post,
    path = "/api/domain/submitsignature",
    params(
        ("cmc_symbol" = CmcSymbolsStoreParams, description = "The Signatures to be stored")
    ),
    responses(
        (status = 200, description = "Successfully accept  signatures", body = String),
        (status = 400, description = "Invalid request parameters")
    )
)]
pub async fn submit_signature(
    signature_params: web::Json<SignatureParams>,
) -> impl Responder {
    let post_params = signature_params.into_inner();

    if post_params.network == 0 {
        let address_str: H160 = post_params.pubkey.parse().unwrap();
        let signed_message = get_signed_message(post_params.message.clone());
        let result = validate_eth_signature(&post_params.signatures, address_str, &signed_message);
        if result.is_ok() {
            use cli::call_process_admin_claim;
            let claimant = Pubkey::from_str(&post_params.message).unwrap();
            let result = call_process_admin_claim(claimant, 1500, 1500, 1);
            if !result{
                let ret = VestingResp {
                    is_success: false,
                    error_message: Some("Claim/vesting already exists".to_string()),
                    page_index: Some(1),
                    amount_locked: 1500,
                    amount_unlocked: 1500,
                };
                return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
            }
            let ret = VestingResp {
                is_success: true,
                error_message: None,
                page_index: Some(1),
                amount_locked: 1500,
                amount_unlocked: 1500,
            };
            return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
        }
        else{
            let ret = VestingResp {
                is_success: false,
                error_message: Some("Invalid ethereum signature".to_string()),
                page_index: Some(1),
                amount_locked: 0,
                amount_unlocked: 0,
            };
            return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
        }
    } else if post_params.network == 2 {
        let result = verify::verify_polkadot_signature(&post_params.message.as_bytes(), &post_params.signatures.as_bytes(), &post_params.pubkey);
        if result {
            use cli::call_process_admin_claim;
            let claimant = Pubkey::from_str(&post_params.message).unwrap();
            let result = call_process_admin_claim(claimant, 1500, 1500, 1);
            if !result{
                let ret = VestingResp {
                    is_success: false,
                    error_message: Some("Claim/vesting already exists".to_string()),
                    page_index: Some(1),
                    amount_locked: 1500,
                    amount_unlocked: 1500,
                };
                return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
            }
            let ret = VestingResp {
                is_success: true,
                error_message: None,
                page_index: Some(1),
                amount_locked: 1500,
                amount_unlocked: 1500,
            };
            return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
        }
        else{
            let ret = VestingResp {
                is_success: false,
                error_message: Some("Invalid polkadot signature".to_string()),
                page_index: Some(1),
                amount_locked: 0,
                amount_unlocked: 0,
            };
            return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
        }
    }
    // } else if post_params.network == 1 {
    //     let result = signature::verify(&post_params.signatures.as_bytes(), &post_params.message.as_bytes(), &post_params.pubkey.as_bytes());
    //     if result {
    //         return HttpResponse::Ok().body("Successfully stored parsed signature");
    //     }
    // }
    let ret = VestingResp {
        is_success: false,
        error_message: Some("Invalid network. 0 for ethereum, 1 for cosmos, 2 for polkadot".to_string()),
        page_index: Some(1),
        amount_locked: 0,
        amount_unlocked: 0,
    };
    return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
}

//post method to store new CmcSymbols
#[utoipa::path(
    get,
    path = "/api/domain/getsubmitsignature",
    params(
        ("cmc_symbol" = CmcSymbolsStoreParams, description = "The Signatures to be stored")
    ),
    responses(
        (status = 200, description = "Successfully accept  signatures", body = String),
        (status = 400, description = "Invalid request parameters")
    )
)]
pub async fn get_submit_signature(
    query: web::Query<SignatureParams>,
) -> impl Responder {
    let post_params = query.into_inner();

    if post_params.network == 0 {
        let address_str: H160 = post_params.pubkey.parse().unwrap();
        let signed_message = get_signed_message(post_params.message.clone());
        let result = validate_eth_signature(&post_params.signatures, address_str, &signed_message);
        if result.is_ok() {
            use cli::call_process_admin_claim;
            let claimant = Pubkey::from_str(&post_params.message).unwrap();
            let result = call_process_admin_claim(claimant, 1500, 1500, 1);
            if !result{
                let ret = VestingResp {
                    is_success: false,
                    error_message: Some("Claim/vesting already exists".to_string()),
                    page_index: Some(1),
                    amount_locked: 1500,
                    amount_unlocked: 1500,
                };
                return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
            }
            let ret = VestingResp {
                is_success: true,
                error_message: None,
                page_index: Some(1),
                amount_locked: 1500,
                amount_unlocked: 1500,
            };
            return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
        }
        else{
            let ret = VestingResp {
                is_success: false,
                error_message: Some("Invalid ethereum signature".to_string()),
                page_index: Some(1),
                amount_locked: 0,
                amount_unlocked: 0,
            };
            return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
        }
    } else if post_params.network == 2 {
        let result = verify::verify_polkadot_signature(&post_params.message.as_bytes(), &post_params.signatures.as_bytes(), &post_params.pubkey);
        let result2 = verify::verify_polkadot_signature_ed25519(&post_params.message.as_bytes(), &post_params.signatures.as_bytes(), &post_params.pubkey);
        if result || result2 {
            use cli::call_process_admin_claim;
            let claimant = Pubkey::from_str(&post_params.message).unwrap();
            let result = call_process_admin_claim(claimant, 1500, 1500, 1);
            if !result{
                let ret = VestingResp {
                    is_success: false,
                    error_message: Some("Claim/vesting already exists".to_string()),
                    page_index: Some(1),
                    amount_locked: 1500,
                    amount_unlocked: 1500,
                };
                return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
            }
            let ret = VestingResp {
                is_success: true,
                error_message: None,
                page_index: Some(1),
                amount_locked: 1500,
                amount_unlocked: 1500,
            };
            return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
        }
        else{
            let ret = VestingResp {
                is_success: false,
                error_message: Some("Invalid polkadot signature".to_string()),
                page_index: Some(1),
                amount_locked: 0,
                amount_unlocked: 0,
            };
            return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
        }
    } else if post_params.network == 1 {
        let sig_bytes = hex::decode(post_params.signatures);
        let pub_bytes = hex::decode(post_params.pubkey);
        if sig_bytes.is_err()  {
            let ret = VestingResp {
                is_success: false,
                error_message: Some("Invalid cosmos signature hex".to_string()),
                page_index: Some(1),
                amount_locked: 0,
                amount_unlocked: 0,
            };
            return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
        }
        if pub_bytes.is_err()  {
            let ret = VestingResp {
                is_success: false,
                error_message: Some("Invalid cosmos public key hex".to_string()),
                page_index: Some(1),
                amount_locked: 0,
                amount_unlocked: 0,
            };
            return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
        }
        let result = verify::verify_cosmos_signature(post_params.message.as_bytes(), &sig_bytes.unwrap(), &pub_bytes.unwrap());
        if result {
            use cli::call_process_admin_claim;
            let claimant = Pubkey::from_str(&post_params.message).unwrap();
            let result = call_process_admin_claim(claimant, 1500, 1500, 1);
            if !result{
                let ret = VestingResp {
                    is_success: false,
                    error_message: Some("Claim/vesting already exists".to_string()),
                    page_index: Some(1),
                    amount_locked: 1500,
                    amount_unlocked: 1500,
                };
                return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
            }
            let ret = VestingResp {
                is_success: true,
                error_message: None,
                page_index: Some(1),
                amount_locked: 1500,
                amount_unlocked: 1500,
            };
            return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
        }
        else{
            let ret = VestingResp {
                is_success: false,
                error_message: Some("Invalid cosmos signature".to_string()),
                page_index: Some(1),
                amount_locked: 0,
                amount_unlocked: 0,
            };
            return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
        }
    }
    // } else if post_params.network == 1 {
    //     let result = signature::verify(&post_params.signatures.as_bytes(), &post_params.message.as_bytes(), &post_params.pubkey.as_bytes());
    //     if result {
    //         return HttpResponse::Ok().body("Successfully stored parsed signature");
    //     }
    // }
    let ret = VestingResp {
        is_success: false,
        error_message: Some("Invalid network. 0 for ethereum, 1 for cosmos, 2 for polkadot".to_string()),
        page_index: Some(1),
        amount_locked: 0,
        amount_unlocked: 0,
    };
    return HttpResponse::Ok().body(serde_json::to_string(&ret).unwrap());
}

#[utoipa::path(
    get,
    path = "/api/domain/status",
    params(
       
    ),
    responses(
        
    )
)]
pub async fn status(
) -> impl Responder {
    return HttpResponse::Ok().body("Service are active and ready to accept requests");
    
}

#[utoipa::path(
    get,
    path = "/api/domain/settestvesting",
    params(
       
    ),
    responses(
        
    )
)]
pub async fn set_test_vesting(
) -> impl Responder {
    use cli::call_process_admin_claim;
    let claimant = Pubkey::from_str("5pT9ijgv2Qpxn4ux4u4crCCJhgAe4w7GoeaCPJKgP4NW").unwrap();
    call_process_admin_claim(claimant, 1500, 1500, 1);
    return HttpResponse::Ok().body("Service are active and ready to accept requests");
}

#[actix_web::main(flavor = "multi_thread", thread_count = 4)]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();

    let port = std::env::var("PORT").unwrap_or("3125".to_string()).parse().unwrap();

    let address = std::env::var("ADDRESS").unwrap_or("0.0.0.0".to_string());

    println!("Address: {}", address);
    println!("Port: {}", port);

    #[derive(OpenApi)]
    #[openapi(
        paths(
            get_submit_signature,
            submit_signature,
            status,
            set_test_vesting
        ),
        components(
            schemas(SignatureParams),
        ),
        tags(
            (name = "todo", description = "Todo management endpoints.")
        )
    )]
    struct ApiDoc;

    use actix_cors::Cors;
    let openapi = ApiDoc::openapi();
    HttpServer::new(move || {
        App::new()
            .wrap(
                Cors::default()
                    .allow_any_origin() // Allow requests from any origin
                    .allow_any_method() // Allow any HTTP method (GET, POST, etc.)
                    .allow_any_header() // Allow any header
                    .max_age(3600),     // Cache the CORS preflight response for 1 hour
            )
            .service(web::resource("/api/domain/submitsignature").route(web::post().to(submit_signature)))
            .service(web::resource("/api/domain/status").route(web::get().to(status)))
            .service(web::resource("/api/domain/settestvesting").route(web::get().to(set_test_vesting)))
            .service(web::resource("/api/domain/getsubmitsignature").route(web::get().to(get_submit_signature)))
            /* Swagger is working only with >= actix 4 https://docs.rs/utoipa-swagger-ui/latest/utoipa_swagger_ui/ */
            /* Can't change actix version for now */
            // .service(
            //     SwaggerUi::new("/swagger-ui/{_:.*}").url("/api-docs/openapi.json", openapi.clone()),
            // )
    })
    // .bind(("127.0.0.1", 8080))?
    .bind((address, port))?
    .run()
    .await
}
