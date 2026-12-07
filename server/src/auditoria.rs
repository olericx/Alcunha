use crate::auth::UsuarioAutenticado;
use axum::{extract::State, http::HeaderMap, Json};
use shared::LogAuditoria;
use sqlx::{FromRow, PgPool};
use std::net::SocketAddr;

#[derive(FromRow)]
struct AuditoriaRow {
    id: i32,
    data_hora: String,
    usuario: String,
    acao: String,
    observacao: String,
    ip_origem: String,
}

pub fn extrair_ip(headers: &HeaderMap, addr: SocketAddr) -> String {
    if let Some(forwarded) = headers.get("x-forwarded-for") {
        if let Ok(ip_str) = forwarded.to_str() {
            if let Some(primeiro_ip) = ip_str.split(',').next() {
                return primeiro_ip.trim().to_string();
            }
        }
    }
    addr.ip().to_string()
}

pub async fn registrar(pool: &PgPool, usuario: &str, acao: &str, obs: &str, ip: &str) {
    let _ = sqlx::query(
        "INSERT INTO auditoria (usuario, acao, observacao, ip_origem) VALUES ($1, $2, $3, $4)",
    )
    .bind(usuario)
    .bind(acao)
    .bind(obs)
    .bind(ip)
    .execute(pool)
    .await;
}

// Rota protegida: apenas usuários autenticados com Token JWT válido podem ler
pub async fn listar(
    _auth: UsuarioAutenticado,
    State(pool): State<PgPool>,
) -> Json<Vec<LogAuditoria>> {
    let linhas = sqlx::query_as::<_, AuditoriaRow>(
        "SELECT id, TO_CHAR(data_hora, 'DD/MM/YYYY HH24:MI:SS') as data_hora, usuario, acao, observacao, ip_origem 
         FROM auditoria ORDER BY id DESC LIMIT 100",
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    let lista = linhas
        .into_iter()
        .map(|row| LogAuditoria {
            id: row.id as i64,
            data_hora: row.data_hora,
            usuario: row.usuario,
            acao: row.acao,
            observacao: row.observacao,
            ip_origem: row.ip_origem,
        })
        .collect();

    Json(lista)
}
