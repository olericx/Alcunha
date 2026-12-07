mod api;
mod auditoria;
mod entidades;
mod estado;
mod login;
mod tema;

use eframe::egui;
use entidades::TelaEntidades;
use estado::{EstadoRede, MenuAtivo};
use login::TelaLogin;
use std::sync::{Arc, Mutex};
use tema::TemaSistema;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([860.0, 540.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Rust ERP",
        opcoes,
        Box::new(|_cc| Ok(Box::new(MeuSistema::default()))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window().unwrap().document().unwrap();
        let canvas = document
            .get_element_by_id("canvas_rust")
            .unwrap()
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .unwrap();

        eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|_cc| Ok(Box::new(MeuSistema::default()))),
            )
            .await
            .expect("Falha ao iniciar no navegador");
    });
}

#[derive(Default)]
struct MeuSistema {
    tela_login: TelaLogin,
    tela_entidades: TelaEntidades,
    estado: Arc<Mutex<EstadoRede>>,
}

impl eframe::App for MeuSistema {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let (logado, menu_ativo, nome_logado, mut tema_atual) = {
            let st = self.estado.lock().unwrap();
            (
                st.logado,
                st.menu_ativo.clone(),
                st.nome_logado.clone(),
                st.tema_usuario,
            )
        };

        // 1. Na tela de Login, mantém sempre o tema Azul Noturno padrão
        if !logado {
            TemaSistema::AzulNoturno.aplicar(ctx);
            self.tela_login.desenhar(ctx, &self.estado);
            return;
        }

        // 2. Quando logado, aplica o tema salvo do usuário
        tema_atual.aplicar(ctx);

        // Barra Superior com Seletor de Tema Persistente + Sair
        egui::TopBottomPanel::top("barra_topo").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.heading("Rust ERP");

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Sair").clicked() {
                        let token_atual = self.estado.lock().unwrap().token.clone();
                        api::enviar_logout(token_atual, ctx.clone());

                        *self.estado.lock().unwrap() = EstadoRede::default();
                        self.tela_login.senha_input.clear();
                        self.tela_entidades.limpar();
                    }

                    ui.separator();

                    let tema_anterior = tema_atual;
                    egui::ComboBox::from_id_salt("seletor_tema")
                        .selected_text(tema_atual.nome())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut tema_atual,
                                TemaSistema::AzulNoturno,
                                TemaSistema::AzulNoturno.nome(),
                            );
                            ui.selectable_value(
                                &mut tema_atual,
                                TemaSistema::Escuro,
                                TemaSistema::Escuro.nome(),
                            );
                            ui.selectable_value(
                                &mut tema_atual,
                                TemaSistema::Claro,
                                TemaSistema::Claro.nome(),
                            );
                        });

                    // Se o usuário trocou o tema, atualiza na memória e grava no PostgreSQL
                    if tema_atual != tema_anterior {
                        self.estado.lock().unwrap().tema_usuario = tema_atual;
                        api::atualizar_tema_usuario(
                            tema_atual,
                            Arc::clone(&self.estado),
                            ctx.clone(),
                        );
                    }

                    ui.separator();
                    ui.label(format!("Usuário: {}", nome_logado));
                });
            });
            ui.add_space(4.0);
        });

        // Menu Lateral
        egui::SidePanel::left("menu_lateral")
            .resizable(false)
            .default_width(150.0)
            .show(ctx, |ui| {
                ui.add_space(10.0);
                ui.label("MÓDULOS");
                ui.separator();
                ui.add_space(5.0);

                if ui
                    .selectable_label(menu_ativo == MenuAtivo::Inicio, "🏠 Início")
                    .clicked()
                {
                    self.estado.lock().unwrap().menu_ativo = MenuAtivo::Inicio;
                }

                ui.add_space(5.0);

                if ui
                    .selectable_label(menu_ativo == MenuAtivo::Entidades, "📋 Entidades")
                    .clicked()
                {
                    self.estado.lock().unwrap().menu_ativo = MenuAtivo::Entidades;
                    api::buscar_entidades(Arc::clone(&self.estado), ctx.clone());
                }

                ui.add_space(5.0);

                if ui
                    .selectable_label(menu_ativo == MenuAtivo::Auditoria, "🛡 Auditoria")
                    .clicked()
                {
                    self.estado.lock().unwrap().menu_ativo = MenuAtivo::Auditoria;
                    api::buscar_auditoria(Arc::clone(&self.estado), ctx.clone());
                }
            });

        // Painel Central
        egui::CentralPanel::default().show(ctx, |ui| match menu_ativo {
            MenuAtivo::Inicio => {}
            MenuAtivo::Entidades => {
                self.tela_entidades.desenhar(ui, ctx, &self.estado);
            }
            MenuAtivo::Auditoria => {
                auditoria::desenhar(ui, ctx, &self.estado);
            }
        });
    }
}
