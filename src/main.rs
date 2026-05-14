mod assets;

use actix_web::{App, HttpResponse, HttpServer, Responder, get};
use maud::{Markup, html};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn letter_banner(port: u16) -> String {
    let url = format!("http://0.0.0.0:{}", port);
    format!(
        "\n  L  v{version}\n     {url}\n",
        version = VERSION,
        url = url,
    )
}

fn layout(title: &str, content: Markup) -> Markup {
    html! {
        (maud::DOCTYPE)
        html {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) }
                link rel="stylesheet" href="/assets/tachyons.css";
            }
            body .bg-near-white.dark-gray.serif.mw6.mw7-l.center.pa4.lh-copy {
                (content)
            }
        }
    }
}

#[get("/")]
async fn index() -> impl Responder {
    let body = layout(
        "lettre",
        html! {
            header .tc.mt5.mb4 {
                h1 .f-headline.serif.ma0 { "L" }
                p .f4.mid-gray.mt2 { "Just articles" }
            }
            section {
                p .mid-gray.tc { "Nothing here yet." }
            }
        },
    );
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(body.into_string())
}

#[get("/up")]
async fn up() -> impl Responder {
    HttpResponse::Ok().finish()
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8080);

    print!("{}", letter_banner(port));

    HttpServer::new(|| {
        App::new()
            .service(index)
            .service(up)
            .service(assets::assets)
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
}

#[cfg(test)]
mod tests {
    use actix_web::{App, http::StatusCode, test};

    use super::*;

    #[actix_web::test]
    async fn test_up_get() {
        let app = test::init_service(App::new().service(up)).await;
        let req = test::TestRequest::get().uri("/up").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
    }

    #[actix_web::test]
    async fn test_up_post() {
        let app = test::init_service(App::new().service(up)).await;
        let req = test::TestRequest::post().uri("/up").to_request();
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_client_error());
    }
}
