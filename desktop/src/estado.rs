use crate::tema::TemaSistema;
use shared::{Entidade, LogAuditoria};

#[derive(PartialEq, Clone)]
pub enum MenuAtivo {
    Inicio,
    Entidades,
    Auditoria,
}

pub struct EstadoRede {
    pub logado: bool,
    pub token: String,
    pub tema_usuario: TemaSistema,
    pub menu_ativo: MenuAtivo,
    pub carregando: bool,
    pub mensagem_erro: Option<String>,
    pub nome_logado: String,
    pub entidades: Vec<Entidade>,
    pub logs_auditoria: Vec<LogAuditoria>,
}

impl Default for EstadoRede {
    fn default() -> Self {
        Self {
            logado: false,
            token: String::new(),
            tema_usuario: TemaSistema::AzulNoturno,
            menu_ativo: MenuAtivo::Inicio,
            carregando: false,
            mensagem_erro: None,
            nome_logado: String::new(),
            entidades: Vec::new(),
            logs_auditoria: Vec::new(),
        }
    }
}
