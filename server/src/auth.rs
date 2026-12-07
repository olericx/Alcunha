use crate::auditoria;
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    async_trait,
    extract::{ConnectInfo, FromRequestParts, State},
    http::{request::Parts, HeaderMap, StatusCode},
    Json,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use shared::{LoginRequest, LoginResponse};
use sqlx::PgPool;
use std::net::SocketAddr;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // login do usuário autenticado
    pub exp: usize,  // timestamp de expiração
}

// Extrator que bloqueia automaticamente qualquer rota protegida sem Token JWT válido
pub struct UsuarioAutenticado {
    pub login: String,
}

#[async_trait]
impl<S> FromRequestParts<S> for UsuarioAutenticado
where
    S: Send + Sync,
{
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .ok_or(StatusCode::UNAUTHORIZED)?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or(StatusCode::UNAUTHORIZED)?;

        let secret = std::env::var("JWT_SECRET").map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        let dados_token = decode::<Claims>(
            token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

        Ok(UsuarioAutenticado {
            login: dados_token.claims.sub,
        })
    }
}

pub fn gerar_hash_senha(senha: &str) -> String {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(senha.as_bytes(), &salt)
        .expect("Erro ao criptografar senha")
        .to_string()
}

pub fn verificar_senha(senha_digitada: &str, hash_banco: &str) -> bool {
    let Ok(parsed_hash) = PasswordHash::new(hash_banco) else {
        return false;
    };
    Argon2::default()
        .verify_password(senha_digitada.as_bytes(), &parsed_hash)
        .is_ok()
}

fn gerar_jwt(login: &str) -> String {
    let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET não definido");
    let agora = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as usize;

    let claims = Claims {
        sub: login.to_string(),
        exp: agora + (8 * 3600), // Token válido por 8 horas
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .expect("Erro ao assinar JWT")
}

pub async fn login(
    State(pool): State<PgPool>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(dados): Json<LoginRequest>,
) -> Json<LoginResponse> {
    let ip = auditoria::extrair_ip(&headers, addr);
    let login_limpo = dados.login.trim();

    let resultado: Option<(String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT nome, senha, tema FROM entidade WHERE login = $1 AND eh_usuario = TRUE",
    )
    .bind(login_limpo)
    .fetch_optional(&pool)
    .await
    .unwrap_or(None);

    let autorizado = match resultado {
        Some((nome, Some(hash_salvo), tema)) if verificar_senha(&dados.senha, &hash_salvo) => {
            Some((nome, tema.unwrap_or_else(|| "azul_noturno".to_string())))
        }
        _ => None,
    };

    match autorizado {
        Some((nome, tema)) => {
            let token = gerar_jwt(login_limpo);

            auditoria::registrar(
                &pool,
                login_limpo,
                "LOGIN",
                &format!("Usuário '{}' ({}) entrou no sistema.", login_limpo, nome),
                &ip,
            )
            .await;

            Json(LoginResponse {
                sucesso: true,
                mensagem: "Login aprovado!".into(),
                nome_entidade: nome,
                token,
                tema,
            })
        }
        None => {
            auditoria::registrar(
                &pool,
                login_limpo,
                "FALHA_LOGIN",
                &format!("Tentativa de login falhou para '{}'.", login_limpo),
                &ip,
            )
            .await;

            Json(LoginResponse {
                sucesso: false,
                mensagem: "Login inválido ou entidade sem permissão de acesso.".into(),
                nome_entidade: String::new(),
                token: String::new(),
                tema: "azul_noturno".into(),
            })
        }
    }
}

// Rota protegida por JWT: extrai o usuário direto do token assinado
pub async fn logout(
    auth: UsuarioAutenticado,
    State(pool): State<PgPool>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Json<bool> {
    let ip = auditoria::extrair_ip(&headers, addr);
    auditoria::registrar(
        &pool,
        &auth.login,
        "LOGOUT",
        &format!("Usuário '{}' saiu do sistema.", auth.login),
        &ip,
    )
    .await;
    Json(true)
}
