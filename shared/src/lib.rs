use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LoginRequest {
    pub login: String,
    pub senha: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LoginResponse {
    pub sucesso: bool,
    pub mensagem: String,
    pub nome_entidade: String,
    pub token: String,
    pub tema: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AlterarTemaRequest {
    pub tema: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Entidade {
    pub id: i64,
    pub nome: String,
    pub endereco: Option<String>,
    pub login: Option<String>,
    pub eh_usuario: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SalvarEntidadeRequest {
    pub nome: String,
    pub endereco: String,
    pub login: String,
    pub senha: String,
    pub eh_usuario: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LogAuditoria {
    pub id: i64,
    pub data_hora: String,
    pub usuario: String,
    pub acao: String,
    pub observacao: String,
    pub ip_origem: String,
}
