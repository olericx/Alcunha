use crate::estado::{EstadoRede, MenuAtivo};
use crate::tema::TemaSistema;
use eframe::egui;
use shared::{
    AlterarTemaRequest, Entidade, LogAuditoria, LoginRequest, LoginResponse, SalvarEntidadeRequest,
};
use std::sync::{Arc, Mutex};

fn obter_base_url() -> String {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Ok(conteudo) = std::fs::read_to_string(".env") {
            for linha in conteudo.lines() {
                if let Some(url) = linha.strip_prefix("API_URL=") {
                    let limpa = url.trim().trim_matches('"').trim_matches('\'');
                    if !limpa.is_empty() {
                        return limpa.to_string();
                    }
                }
            }
        }
    }

    option_env!("API_URL")
        .unwrap_or("http://localhost:3000")
        .to_string()
}

fn anexar_token(req: &mut ehttp::Request, estado_arc: &Arc<Mutex<EstadoRede>>) {
    let token = estado_arc.lock().unwrap().token.clone();
    if !token.is_empty() {
        req.headers.insert("Authorization", format!("Bearer {}", token));
    }
}

pub fn buscar_entidades(estado_arc: Arc<Mutex<EstadoRede>>, ctx: egui::Context) {
    let url = format!("{}/entidades", obter_base_url());
    let mut req = ehttp::Request::get(url);
    anexar_token(&mut req, &estado_arc);

    let estado_resp = Arc::clone(&estado_arc);
    ehttp::fetch(req, move |resultado| {
        if let Ok(resp) = resultado {
            if let Ok(lista) = serde_json::from_slice::<Vec<Entidade>>(&resp.bytes) {
                estado_resp.lock().unwrap().entidades = lista;
            }
        }
        ctx.request_repaint();
    });
}

pub fn buscar_auditoria(estado_arc: Arc<Mutex<EstadoRede>>, ctx: egui::Context) {
    let url = format!("{}/auditoria", obter_base_url());
    let mut req = ehttp::Request::get(url);
    anexar_token(&mut req, &estado_arc);

    let estado_resp = Arc::clone(&estado_arc);
    ehttp::fetch(req, move |resultado| {
        if let Ok(resp) = resultado {
            if let Ok(lista) = serde_json::from_slice::<Vec<LogAuditoria>>(&resp.bytes) {
                estado_resp.lock().unwrap().logs_auditoria = lista;
            }
        }
        ctx.request_repaint();
    });
}

pub fn enviar_login(
    login: String,
    senha: String,
    estado_arc: Arc<Mutex<EstadoRede>>,
    ctx: egui::Context,
) {
    {
        let mut st = estado_arc.lock().unwrap();
        st.carregando = true;
        st.mensagem_erro = None;
    }

    let payload = LoginRequest { login, senha };
    let body = serde_json::to_vec(&payload).unwrap();
    let url = format!("{}/login", obter_base_url());
    let mut req = ehttp::Request::post(url, body);
    req.headers.insert("Content-Type", "application/json");

    ehttp::fetch(req, move |resultado| {
        let mut st = estado_arc.lock().unwrap();
        st.carregando = false;

        match resultado {
            Ok(resp) => {
                if let Ok(login_resp) = serde_json::from_slice::<LoginResponse>(&resp.bytes) {
                    if login_resp.sucesso {
                        st.logado = true;
                        st.token = login_resp.token;
                        st.tema_usuario = TemaSistema::de_codigo(&login_resp.tema);
                        st.menu_ativo = MenuAtivo::Inicio;
                        st.nome_logado = login_resp.nome_entidade;
                    } else {
                        st.mensagem_erro = Some(login_resp.mensagem);
                    }
                }
            }
            Err(err) => {
                st.mensagem_erro = Some(format!("Erro de conexão: {}", err));
            }
        }
        ctx.request_repaint();
    });
}

pub fn enviar_logout(token: String, ctx: egui::Context) {
    let url = format!("{}/logout", obter_base_url());
    let mut req = ehttp::Request::post(url, vec![]);
    if !token.is_empty() {
        req.headers.insert("Authorization", format!("Bearer {}", token));
    }

    ehttp::fetch(req, move |_| {
        ctx.request_repaint();
    });
}

pub fn atualizar_tema_usuario(
    novo_tema: TemaSistema,
    estado_arc: Arc<Mutex<EstadoRede>>,
    ctx: egui::Context,
) {
    let payload = AlterarTemaRequest {
        tema: novo_tema.para_codigo().to_string(),
    };
    let body = serde_json::to_vec(&payload).unwrap();
    let url = format!("{}/usuario/tema", obter_base_url());
    let mut req = ehttp::Request::post(url, body);
    req.method = "PUT".to_string();
    req.headers.insert("Content-Type", "application/json");
    anexar_token(&mut req, &estado_arc);

    ehttp::fetch(req, move |_| {
        ctx.request_repaint();
    });
}

pub fn salvar_entidade(
    id_edicao: Option<i64>,
    payload: SalvarEntidadeRequest,
    estado_arc: Arc<Mutex<EstadoRede>>,
    ctx: egui::Context,
) {
    let base = obter_base_url();
    let body = serde_json::to_vec(&payload).unwrap();
    let mut req = if let Some(id) = id_edicao {
        let mut r = ehttp::Request::post(format!("{}/entidades/{}", base, id), body);
        r.method = "PUT".to_string();
        r
    } else {
        ehttp::Request::post(format!("{}/entidades", base), body)
    };
    req.headers.insert("Content-Type", "application/json");
    anexar_token(&mut req, &estado_arc);

    let estado_resp = Arc::clone(&estado_arc);
    ehttp::fetch(req, move |_| {
        buscar_entidades(estado_resp, ctx);
    });
}

pub fn excluir_entidade(id: i64, estado_arc: Arc<Mutex<EstadoRede>>, ctx: egui::Context) {
    let url = format!("{}/entidades/{}", obter_base_url(), id);
    let mut req = ehttp::Request::get(url);
    req.method = "DELETE".to_string();
    anexar_token(&mut req, &estado_arc);

    let estado_resp = Arc::clone(&estado_arc);
    ehttp::fetch(req, move |_| {
        buscar_entidades(estado_resp, ctx);
    });
}
