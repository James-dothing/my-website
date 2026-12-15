use axum::{Json, Router, http::{StatusCode, header, HeaderMap}, routing::{get, post}, extract::{State, Query}};
use serde::Deserialize;
use serde_json::json;
use std::{net::UdpSocket, fs, path::Path, time::{SystemTime, UNIX_EPOCH}};
use sqlx::{PgPool, postgres::PgPoolOptions};
use bytes::Bytes;
mod database_api;
mod webhook_api;
mod json_handler;
mod toml_reader;
mod background_noise_generator;

#[tokio::main]
async fn main() {
    /*
        config_gitprivate.toml is just my key on my machine
        i'm doing this because i don't wanna acidently leak it lol
    */
    let config_text = if Path::new("config_gitprivate.toml").exists() {fs::read_to_string("config_gitprivate.toml").expect("Failed to read config_gitprivate.toml")} else {fs::read_to_string("config.toml").expect("Failed to read config.toml")};
    let config_toml = toml_reader::read(config_text).unwrap();
    let server_section = config_toml.find_section("server").unwrap_or_else(|| {panic!("Cannot find server section at config.toml");});
    let port = &server_section.find_variable("port").unwrap_or_else(|| {panic!("Cannot find server \"port\" variable at config.toml");}).value;
    let admin_password = &server_section.find_variable("admin_password").unwrap_or_else(|| {panic!("Cannot find server \"admin_password\" variable at config.toml");}).value;
    let database_url = &server_section.find_variable("postgre_sql_key").unwrap_or_else(|| {panic!("Cannot find server \"postgre_sql_key\" variable at config.toml");}).value;
    let discord_section = config_toml.find_section("discord").unwrap_or_else(|| {panic!("Cannot find discord section at config.toml");});
    let webhook_url = &discord_section.find_variable("webhook_url").unwrap_or_else(|| {panic!("Cannot find server \"webhook_url\" variable at config.toml");}).value;
    //println!("help! the keys are chasing me! {}", database_url);
    let pool = PgPoolOptions::new().max_connections(5).connect(database_url.as_str()).await.expect("Failed to connect to PostgreSQL");
    println!("Connected to PostgreSQL!");
    match database_api::create_table_safe(&pool, String::from("userinfo"), String::from("CREATE TABLE userinfo (time TEXT NOT NULL, ip TEXT NOT NULL, city TEXT NOT NULL, region TEXT NOT NULL, country TEXT NOT NULL);")).await {
        Ok(_) => (),
        Err(e) =>{panic!("Something went wrong! {}", e);}
    }

    background_noise_generator::make();

    let index = Bytes::from(tokio::fs::read("web/index.html").await.unwrap());
    let indexcss = Bytes::from(tokio::fs::read("web/index.css").await.unwrap());
    let indexjs = Bytes::from(tokio::fs::read("web/index.js").await.unwrap());
    let profilewebp = Bytes::from(tokio::fs::read("asset/profile.webp").await.unwrap());
    let backgroundindex = Bytes::from(tokio::fs::read("asset/perlin.webp").await.unwrap());
    let userinfojs = Bytes::from(tokio::fs::read("web/getuserinfo.js").await.unwrap());
    let statistics_page = Bytes::from(tokio::fs::read("web/statistics.html").await.unwrap());
    let statisticsjs = Bytes::from(tokio::fs::read("web/statistics.js").await.unwrap());
    let statisticscss = Bytes::from(tokio::fs::read("web/statistics.css").await.unwrap());

    let app = Router::new()
    .route("/", get({let index_clone = index.clone(); move || async move {([(header::CONTENT_TYPE, "text/html; charset=utf-8")],index_clone.clone())}}))
    .route("/index.css", get({let indexcss_clone = indexcss.clone(); move || async move {([(header::CONTENT_TYPE, "text/css; charset=utf-8")],indexcss_clone.clone())}}))
    .route("/index.js", get({let indexjs_clone = indexjs.clone(); move || async move {([(header::CONTENT_TYPE, "application/javascript; charset=utf-8")],indexjs_clone.clone())}}))
    .route("/profile.webp", get({let profilewebp_clone = profilewebp.clone(); move || async move {([(header::CONTENT_TYPE, "image/webp; charset=utf-8")],profilewebp_clone.clone())}}))
    .route("/backgroundindex.webp", get({let backgroundindex_clone = backgroundindex.clone(); move || async move {([(header::CONTENT_TYPE, "image/webp; charset=utf-8")],backgroundindex_clone.clone())}}))
    .route("/userinfo", post(userinfo))
    .route("/userinfo.js", get({let userinfojs_clone = userinfojs.clone(); move || async move {([(header::CONTENT_TYPE, "application/javascript; charset=utf-8")], userinfojs_clone.clone())}}))
    .route("/statistics", get({let statistics_clone = statistics_page.clone(); move || async move {([(header::CONTENT_TYPE, "text/html; charset=utf-8")], statistics_clone.clone())}}))
    .route("/statistics/get", post(get_statistics))
    .route("/statistics.js", get({let statistics_clone = statisticsjs.clone(); move || async move {([(header::CONTENT_TYPE, "application/javascript; charset=utf-8")], statistics_clone.clone())}}))
    .route("/statistics.css", get({let statistics_clone = statisticscss.clone(); move || async move {([(header::CONTENT_TYPE, "text/css; charset=utf-8")], statistics_clone.clone())}}))
    .fallback((StatusCode::NOT_FOUND, "404 not found, sorry!\nalso for feature me please replace this with an actual HTML page!"))
    .with_state((pool, webhook_url.clone(), admin_password.clone()));
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await.unwrap();
    println!("Online at:");
    println!("Local: 127.0.0.1:{}", port);
    match get_lan_ip() {
        Ok(ip) => println!("Local network: {}:{}", ip, port),
        Err(e) => println!("Can not get LAN ip: {e}"),
    }
    axum::serve(listener, app).await.unwrap();
}

#[derive(Deserialize)]
struct UserInfoBody {
    ip: String,
    city: Option<String>,
    region: Option<String>,
    country: Option<String>,
}

async fn userinfo(State((db, webhook_url, _)): State<(PgPool, String, String)>, Json(body): Json<UserInfoBody>) -> (StatusCode, Json<serde_json::Value>) {
    let ip = body.ip;
    let city = body.city.unwrap_or(String::from("unknown"));
    let region = body.region.unwrap_or(String::from("unknown"));
    let country = body.country.unwrap_or(String::from("unknown"));
    let ex = format!("INSERT INTO userinfo (time, ip, city, region, country) VALUES ('{}', '{}', '{}', '{}', '{}');", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs().to_string(), ip, city, region, country);
    if webhook_url != "no" {
        let webhook_message = format!("someone just viewed the website! @everyone\nip: ||{}||\ncity: {}\nregion: {}\ncountry: {}", ip, city, region, country);
        webhook_api::send_webhook_background(webhook_url, webhook_message);
    }
    match database_api::execute(&db, ex).await {
        Ok(_) => (StatusCode::CREATED, Json(json!({"success": true}))),
        Err(e) =>{println!("something went wrong! {}", e);
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "error": "Something went wrong! please alert the operator about this!!!"})))}
    }
}

/* async fn statistics(State((db, _)): State<(PgPool, String)>) -> (StatusCode, Json<serde_json::Value>) {
    match database_api::execute(&db, String::from("INSERT INTO posts (title, user_id) VALUES ('HELLOO', 1);")).await {
        Ok(_) => (StatusCode::OK, Json(json!({}))),
        Err(e) =>{ println!("something went wrong! {}", e);
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "error": "Something went wrong! please alert the operator about this!!!"})))}
    }
} */

#[derive(Deserialize)]
struct UserInfoArgument {
    page: Option<String>,
    sort: Option<String>,
    country: Option<String>
}

async fn get_statistics(State((db, _, admin_password)): State<(PgPool, String, String)>, headers: HeaderMap, Query(url_arg): Query<UserInfoArgument>) -> (StatusCode, Json<serde_json::Value>) {
    let authorization = headers.get("authorization").and_then(|value| value.to_str().ok());
    match authorization {
        Some(value) => {
            if value == admin_password {
                let mut argument = String::from("SELECT * FROM userinfo");
                let mut argument_row = String::from("userinfo");
                match url_arg.country {
                    Some(v) => {
                        if sql_safe_char_check(&v) {
                            let f = &format!(" WHERE LOWER(country) = LOWER('{}')", v.replace("--", " "));
                            argument.push_str(f);
                            argument_row.push_str(f);
                        }
                    },
                    None => ()
                }
                match url_arg.sort {
                    Some(v) => {
                        if v.to_lowercase() == "oldest" {
                            argument.push_str(" ORDER BY time::BIGINT ASC");
                        } else {
                            argument.push_str(" ORDER BY time::BIGINT DESC");
                        }
                    },
                    None => {argument.push_str(" ORDER BY time::BIGINT DESC");}
                }
            
                argument.push_str(" LIMIT 50");
            
                match url_arg.page {
                    Some(v) => {
                        match v.parse::<u8>() {
                            Ok(page_number) => {
                                if page_number != 0 {
                                    argument.push_str(&format!(" OFFSET {}", (page_number-1)*50));
                                }
                            },
                            Err(_) => (),
                        }
                    },
                    None => ()
                }
                argument.push(';');
                argument_row.push(';');
                match database_api::get_data(&db, argument).await {
                    Ok(v) => {
                        match database_api::get_row(&db, argument_row).await {
                            Ok(row) => {
                                (StatusCode::OK, Json(json!({
                                    "success": true,
                                    "rows": row,
                                    "data": json_handler::database_to_json(v)})))
                            }
                            Err(e) => {
                                println!("something went wrong! {}", e);
                                (StatusCode::INTERNAL_SERVER_ERROR,Json(json!({"success": false, "error":e.to_string()})))
                            }
                        }
                    }
                    Err(e) =>{
                        println!("something went wrong! {}", e);
                        (StatusCode::INTERNAL_SERVER_ERROR,Json(json!({"success": false, "error":e.to_string()})))}
                }
            } else {
                (StatusCode::UNAUTHORIZED, Json(json!({"success": false, "error": "Unauthorized"})))
            }
        },
        None => (StatusCode::UNAUTHORIZED, Json(json!({"success": false, "error": "Unauthorized"}))),
    }
}

fn sql_safe_char_check(input: &String) -> bool {
    input.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

fn get_lan_ip() -> std::io::Result<std::net::IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.connect("8.8.8.8:80")?;
    Ok(socket.local_addr()?.ip())
}
