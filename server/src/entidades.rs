use crate::{
    auditoria,
    auth::{self, UsuarioAutenticado},
};
use axum::{
    extract::{ConnectInfo, Path, State},
    http::HeaderMap,
    Json,
};
use shared::{AlterarTemaRequest, Entidade, SalvarEntidadeRequest};
use sqlx::{FromRow, PgPool};
use std::net::SocketAddr;

#[derive(FromRow)]
struct EntidadeRow {
    id: i32,
    nome: String,
    endereco: Option<String>,
    login: Option<String>,
    eh_usuario: bool,
}

pub async fn listar(
    _auth: UsuarioAutenticado,
    State(pool): State<PgPool>,
) -> Json<Vec<Entidade>> {
    let linhas = sqlx::query_as::<_, EntidadeRow>(
        "SELECT id, nome, endereco, login, eh_usuario FROM entidade ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    let lista = linhas
        .into_iter()
        .map(|row| Entidade {
            id: row.id as i64,
            nome: row.nome,
            endereco: row.endereco,
            login: row.login,
            eh_usuario: row.eh_usuario,
        })
        .collect();

    Json(lista)
}

pub async fn criar(
    auth: UsuarioAutenticado,
    State(pool): State<PgPool>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(nova): Json<SalvarEntidadeRequest>,
) -> Json<bool> {
    if nova.nome.trim().is_empty() {
        return Json(false);
    }

    let ip = auditoria::extrair_ip(&headers, addr);
    let end_opt = if nova.endereco.trim().is_empty() { None } else { Some(nova.endereco.trim().to_string()) };
    let login_opt = if nova.login.trim().is_empty() { None } else { Some(nova.login.trim().to_string()) };
    let senha_hash_opt = if nova.senha.trim().is_empty() {
        None
    } else {
        Some(auth::gerar_hash_senha(&nova.senha))
    };

    let res = sqlx::query(
        "INSERT INTO entidade (nome, endereco, login, senha, eh_usuario) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(nova.nome.trim())
    .bind(&end_opt)
    .bind(&login_opt)
    .bind(&senha_hash_opt)
    .bind(nova.eh_usuario)
    .execute(&pool)
    .await;

    if res.is_ok() {
        auditoria::registrar(
            &pool,
            &auth.login,
            "CADASTRO",
            &format!(
                "Cadastrou entidade '{}' (Login: {}, Usuário: {}).",
                nova.nome.trim(),
                login_opt.unwrap_or_else(|| "nenhum".into()),
                if nova.eh_usuario { "Sim" } else { "Não" }
            ),
            &ip,
        )
        .await;
        Json(true)
    } else {
        Json(false)
    }
}

pub async fn atualizar(
    auth: UsuarioAutenticado,
    State(pool): State<PgPool>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Path(id): Path<i32>,
    Json(dados): Json<SalvarEntidadeRequest>,
) -> Json<bool> {
    if dados.nome.trim().is_empty() {
        return Json(false);
    }

    let ip = auditoria::extrair_ip(&headers, addr);
    let end_opt = if dados.endereco.trim().is_empty() { None } else { Some(dados.endereco.trim().to_string()) };
    let login_opt = if dados.login.trim().is_empty() { None } else { Some(dados.login.trim().to_string()) };

    let res = if dados.senha.trim().is_empty() {
        sqlx::query(
            "UPDATE entidade SET nome = $1, endereco = $2, login = $3, eh_usuario = $4 WHERE id = $5",
        )
        .bind(dados.nome.trim())
        .bind(&end_opt)
        .bind(&login_opt)
        .bind(dados.eh_usuario)
        .bind(id)
        .execute(&pool)
        .await
    } else {
        let nova_senha_hash = auth::gerar_hash_senha(&dados.senha);
        sqlx::query(
            "UPDATE entidade SET nome = $1, endereco = $2, login = $3, senha = $4, eh_usuario = $5 WHERE id = $6",
        )
        .bind(dados.nome.trim())
        .bind(&end_opt)
        .bind(&login_opt)
        .bind(&nova_senha_hash)
        .bind(dados.eh_usuario)
        .bind(id)
        .execute(&pool)
        .await
    };

    if res.is_ok() {
        auditoria::registrar(
            &pool,
            &auth.login,
            "ALTERACAO",
            &format!(
                "Alterou entidade #{} para '{}' (Usuário: {}).",
                id,
                dados.nome.trim(),
                if dados.eh_usuario { "Sim" } else { "Não" }
            ),
            &ip,
        )
        .await;
        Json(true)
    } else {
        Json(false)
    }
}

pub async fn excluir(
    auth: UsuarioAutenticado,
    State(pool): State<PgPool>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Path(id): Path<i32>,
) -> Json<bool> {
    let ip = auditoria::extrair_ip(&headers, addr);

    let ent_alvo: Option<(String, Option<String>)> =
        sqlx::query_as("SELECT nome, login FROM entidade WHERE id = $1")
            .bind(id)
            .fetch_optional(&pool)
            .await
            .unwrap_or(None);

    if let Some((nome_alvo, login_alvo)) = ent_alvo {
        if login_alvo.as_deref() == Some("admin") {
            return Json(false);
        }

        let res = sqlx::query("DELETE FROM entidade WHERE id = $1")
            .bind(id)
            .execute(&pool)
            .await;

        if res.is_ok() {
            auditoria::registrar(
                &pool,
                &auth.login,
                "EXCLUSAO",
                &format!("Excluiu entidade #{} ('{}').", id, nome_alvo),
                &ip,
            )
            .await;
            return Json(true);
        }
    }

    Json(false)
}

// Salva a preferência de tema do usuário autenticado no PostgreSQL
pub async fn salvar_tema(
    auth: UsuarioAutenticado,
    State(pool): State<PgPool>,
    Json(dados): Json<AlterarTemaRequest>,
) -> Json<bool> {
    let res = sqlx::query("UPDATE entidade SET tema = $1 WHERE login = $2")
        .bind(&dados.tema)
        .bind(&auth.login)
        .execute(&pool)
        .await;

    Json(res.is_ok())
}
