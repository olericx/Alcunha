use crate::api;
use crate::estado::EstadoRede;
use eframe::egui;
use shared::SalvarEntidadeRequest;
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct TelaEntidades {
    pub editando_id: Option<i64>,
    pub form_nome: String,
    pub form_endereco: String,
    pub form_login: String,
    pub form_senha: String,
    pub form_eh_usuario: bool,
}

impl TelaEntidades {
    pub fn limpar(&mut self) {
        self.editando_id = None;
        self.form_nome.clear();
        self.form_endereco.clear();
        self.form_login.clear();
        self.form_senha.clear();
        self.form_eh_usuario = false;
    }

    pub fn desenhar(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        estado: &Arc<Mutex<EstadoRede>>,
    ) {
        ui.heading("Manutenção de Entidades");
        ui.add_space(8.0);

        egui::Frame::group(ui.style()).show(ui, |ui| {
            let titulo = match self.editando_id {
                Some(id) => format!("Alterando Entidade #{}", id),
                None => "Cadastrar Nova Entidade".to_string(),
            };
            ui.label(titulo);
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.form_nome)
                        .desired_width(220.0)
                        .hint_text("Nome completo"),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut self.form_endereco)
                        .desired_width(300.0)
                        .hint_text("Endereço completo"),
                );
            });

            ui.add_space(6.0);

            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.form_login)
                        .desired_width(140.0)
                        .hint_text("Login"),
                );
                let hint_senha = if self.editando_id.is_some() {
                    "Nova senha (opcional)"
                } else {
                    "Senha"
                };
                ui.add(
                    egui::TextEdit::singleline(&mut self.form_senha)
                        .password(true)
                        .desired_width(150.0)
                        .hint_text(hint_senha),
                );
                ui.checkbox(&mut self.form_eh_usuario, "Usuário");

                if ui.button("Salvar").clicked() && !self.form_nome.trim().is_empty() {
                    let payload = SalvarEntidadeRequest {
                        nome: self.form_nome.trim().to_string(),
                        endereco: self.form_endereco.trim().to_string(),
                        login: self.form_login.trim().to_string(),
                        senha: self.form_senha.clone(),
                        eh_usuario: self.form_eh_usuario,
                    };
                    api::salvar_entidade(
                        self.editando_id,
                        payload,
                        Arc::clone(estado),
                        ctx.clone(),
                    );
                    self.limpar();
                }

                if self.editando_id.is_some() && ui.button("Cancelar").clicked() {
                    self.limpar();
                }
            });
        });

        ui.add_space(12.0);
        ui.label("Registros Cadastrados:");
        ui.add_space(5.0);

        let entidades = estado.lock().unwrap().entidades.clone();
        egui::ScrollArea::vertical().show(ui, |ui| {
            for ent in entidades {
                let eh_admin = ent.login.as_deref() == Some("admin");

                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        let login_txt = ent.login.clone().unwrap_or_else(|| "sem login".into());
                        let status_txt = if ent.eh_usuario {
                            "[Usuário Ativo]"
                        } else {
                            "[Sem Acesso]"
                        };
                        ui.label(format!(
                            "#{}  {}  ({})  {}",
                            ent.id, ent.nome, login_txt, status_txt
                        ));

                        if let Some(end) = &ent.endereco {
                            if !end.is_empty() {
                                ui.weak(format!("   Endereço: {}", end));
                            }
                        }
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if eh_admin {
                            ui.weak("(Admin Protegido)");
                        } else {
                            if ui.button("Excluir").clicked() {
                                api::excluir_entidade(ent.id, Arc::clone(estado), ctx.clone());
                            }
                            if ui.button("Editar").clicked() {
                                self.editando_id = Some(ent.id);
                                self.form_nome = ent.nome.clone();
                                self.form_endereco = ent.endereco.clone().unwrap_or_default();
                                self.form_login = ent.login.clone().unwrap_or_default();
                                self.form_senha.clear();
                                self.form_eh_usuario = ent.eh_usuario;
                            }
                        }
                    });
                });
                ui.separator();
            }
        });
    }
}
