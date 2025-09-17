use std::sync::Mutex;
use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Kidney {
    id: u32,
    name: String,
    avl: bool,
}

static KIDNEYS: Lazy<Mutex<Vec<Kidney>>> = Lazy::new(|| {
    Mutex::new(vec![
        Kidney {
            id: 1,
            name: "Varun Singha".to_string(),
            avl: true,
        },
        Kidney {
            id: 4,
            name: "Gaurav Kher".to_string(),
            avl: false,
        },
    ])
});

#[derive(Debug, Deserialize)]
struct KidneyInput {
    name: String,
}

#[post("/kidney_donor")]
async fn kidney_donor(req: web::Json<KidneyInput>) -> impl Responder {
    let mut kidneys = KIDNEYS.lock().unwrap();
    let new_id = (kidneys.len() as u32) + 1;

    let new_kidney = Kidney {
        id: new_id,
        name: req.name.clone(),
        avl: true,
    };

    kidneys.push(new_kidney.clone());
    HttpResponse::Created().json(new_kidney)
}

#[get("/kidney_ask")]
async fn kidney_ask() -> impl Responder {
    let kidneys = KIDNEYS.lock().unwrap();
    match kidneys.iter().find(|t| t.avl) {
        Some(k) => HttpResponse::Ok().json(k),
        None => HttpResponse::NotFound().json(("error", "No kidney available")),
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Server running on Port 3000");
    HttpServer::new(|| App::new().service(kidney_donor).service(kidney_ask))
        .bind("127.0.0.1:3000")?
        .run()
        .await
}
