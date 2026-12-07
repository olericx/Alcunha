mod auditoria;
mod auth;
mod entidades;

use axum::{
    routing::{get, post, put},
    Router,
};
use sqlx::postgres::PgPoolOptions;
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .expect("ERRO: Defina DATABASE_URL no arquivo .env ou nas variáveis de ambiente.");
    let _ = std::env::var("JWT_SECRET")
        .expect("ERRO: Defina JWT_SECRET no arquivo .env ou nas variáveis de ambiente.");
    let port = std::env::var("SERVER_PORT").unwrap_or_else(|_| "3000".to_string());

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Erro ao conectar no PostgreSQL");

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS entidade (
            id SERIAL PRIMARY KEY,
            nome VARCHAR(120) NOT NULL,
            endereco VARCHAR(200),
            login VARCHAR(50) UNIQUE,
            senha VARCHAR(255),
            eh_usuario BOOLEAN NOT NULL DEFAULT FALSE,
            tema VARCHAR(30) NOT NULL DEFAULT 'azul_noturno'
        );",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query("ALTER TABLE entidade ADD COLUMN IF NOT EXISTS endereco VARCHAR(200);")
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query("ALTER TABLE entidade ADD COLUMN IF NOT EXISTS tema VARCHAR(30) NOT NULL DEFAULT 'azul_noturno';")
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS auditoria (
            id SERIAL PRIMARY KEY,
            data_hora TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
            usuario VARCHAR(80) NOT NULL,
            acao VARCHAR(30) NOT NULL,
            observacao TEXT NOT NULL,
            ip_origem VARCHAR(60) NOT NULL
        );",
    )
    .execute(&pool)
    .await
    .unwrap();

    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM entidade")
        .fetch_one(&pool)
        .await
        .unwrap();

    if count.0 == 0 {
        let senha_admin_hash = auth::gerar_hash_senha("1234");
        sqlx::query(
            "INSERT INTO entidade (nome, endereco, login, senha, eh_usuario, tema) VALUES ('Administrador', 'Sede Principal', 'admin', $1, TRUE, 'azul_noturno')",
        )
        .bind(senha_admin_hash)
        .execute(&pool)
        .await
        .unwrap();
    }

    let app = Router::new()
        .route("/login", post(auth::login))
        .route("/logout", post(auth::logout))
        .route("/entidades", get(entidades::listar).post(entidades::criar))
        .route("/entidades/:id", put(entidades::atualizar).delete(entidades::excluir))
        .route("/usuario/tema", put(entidades::salvar_tema))
        .route("/auditoria", get(auditoria::listar))
        .layer(CorsLayer::permissive())
        .with_state(pool);

    let endereco_bind = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&endereco_bind).await.unwrap();
    println!("API Rust ERP protegida com JWT rodando em http://{}", endereco_bind);

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}
