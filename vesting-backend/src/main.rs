mod verify;
mod solana_request;

use verify::validate_eth_signature;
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
struct SignatureParams {
    signatures: String,
    pubkey: String,
    message: String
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
    signature_params: web::Json<SignatureParams>,   // Extracting intent_id from the URL path
) -> impl Responder {
    let post_params = signature_params.into_inner();

    return HttpResponse::Ok().body("Successfully stored the CmcSymbol");
    
    // return HttpResponse::BadRequest().body("Failed to store the CmcSymbol");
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

#[actix_web::main(flavor = "multi_thread", thread_count = 4)]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();

    let port = std::env::var("PORT").unwrap_or("9999".to_string()).parse().unwrap();

    let address = std::env::var("ADDRESS").unwrap_or("0.0.0.0".to_string());

    println!("Address: {}", address);
    println!("Port: {}", port);

    #[derive(OpenApi)]
    #[openapi(
        paths(
            submit_signature,
            status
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
