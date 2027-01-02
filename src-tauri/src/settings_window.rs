//! Tela de Configurações (spec 002, FR-021, FR-022, FR-024).
//!
//! Contrato: `specs/002-notch-base/contracts/settings.md`. A janela é criada
//! ao abrir e destruída ao fechar, para não pesar na memória do notch parado.
//! O estado mostrado é montado por uma função pura (`build_view`), testada.

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime, WebviewUrl, WebviewWindowBuilder};

use crate::autostart;
use crate::notch_window::{self, NotchRuntime};
use crate::placement;
use crate::preferences::{self, Edge, Mode, WeekRing};
use crate::provider::ProviderSnapshot;
use crate::providers;
use crate::shortcut::{self, Shortcut, ShortcutError, ShortcutRuntime, ShortcutState};
use crate::theme::{self, Effect, Shape, Theme, ThemeWarning};
use crate::update::{self, UpdateMenuItem, UpdateRuntime};

pub const SETTINGS_LABEL: &str = "settings";
pub const SETTINGS_CHANGED_EVENT: &str = "settings://changed";

/// Botão de atualização na tela (o antigo item do menu).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpdateView {
    pub label: String,
    pub enabled: bool,
}

/// Tudo o que a tela mostra (contracts/settings.md, `get_settings`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    pub version: String,
    pub visible: bool,
    pub scale_percent: u32,
    /// Escala exata, para Cancelar devolver um tamanho feito arrastando a
    /// borda (spec 008, research.md R2).
    pub scale: f64,
    /// Escala do 100% (o padrão), para o slider converter o % mostrado.
    pub default_scale: f64,
    pub can_grow: bool,
    pub can_shrink: bool,
    pub is_default_size: bool,
    /// Tamanho mostrado quando o escolhido não cabe na tela, em % (spec 021).
    pub fitted_percent: Option<u32>,
    pub autostart: bool,
    /// Busca automática de atualizações (spec 007, contracts/preferencia-atualizacao.md).
    pub auto_update: bool,
    /// Esconder com um app em tela cheia (spec 022).
    pub hide_in_fullscreen: bool,
    pub warnings: Vec<String>,
    pub update: Option<UpdateView>,
    /// Estado de cada provedor, na ordem Claude e Codex, para as linhas da
    /// tela (spec 003, FR-017; spec 005, FR-016).
    pub providers: Vec<ProviderSnapshot>,
    /// Seção "Aparência" (spec 004, contracts/appearance-ipc.md).
    pub appearance: AppearanceView,
    /// Notch da pré-visualização ao vivo (spec 015); `None` sem o notch.
    pub preview: Option<notch_window::NotchState>,
    /// IAs na ordem do notch e se aparecem (spec 016).
    pub notch_providers: Vec<preferences::NotchProvider>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceView {
    pub mode: Mode,
    pub edge: Edge,
    pub effect: Effect,
    pub rest_opacity_percent: u32,
    /// FR-017: texto (4,5:1) ou anel (3:1) abaixo do mínimo com essa opacidade.
    pub low_contrast: bool,
    /// Atalho de teclado no texto canônico `Ctrl+Alt+N` (spec 004b).
    pub shortcut: Option<String>,
    pub shortcut_error: Option<ShortcutErrorView>,
    /// Forma escolhida, ou a do tema (spec 006, contracts/shape-ipc.md).
    pub shape: Shape,
    /// Formas oferecidas na tela, na ordem.
    pub shapes: Vec<ShapeOption>,
    /// Gota escolhida com o notch solto: a tela avisa que ela aparece ao
    /// encostar no topo ou na base.
    pub shape_hint: bool,
    /// Traço do anel da semana (spec 013).
    pub week_ring: WeekRing,
}

/// Uma forma da lista da tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ShapeOption {
    pub id: Shape,
    pub name: &'static str,
}

/// Formas na tela (spec 006, FR-002).
pub const SHAPES: [ShapeOption; 6] = [
    ShapeOption {
        id: Shape::Pill,
        name: "Pílula",
    },
    ShapeOption {
        id: Shape::Card,
        name: "Cartão",
    },
    ShapeOption {
        id: Shape::Drop,
        name: "Gota",
    },
    // Spec 010, FR-001.
    ShapeOption {
        id: Shape::Punch,
        name: "Furo na tela",
    },
    ShapeOption {
        id: Shape::Split,
        name: "Dividido",
    },
    ShapeOption {
        id: Shape::Liquid,
        name: "Líquido",
    },
];

/// Aviso do atalho (contracts/shortcut-ipc.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ShortcutErrorView {
    /// A combinação gravada não segue as regras.
    Invalid,
    /// A combinação nova está em uso por outro app; o anterior continua.
    Refused,
    /// O atalho salvo não está funcionando (outro app pegou primeiro).
    InUse,
}

/// Aviso da tela: a última gravação recusada vale mais que a falha antiga.
pub fn shortcut_error_view(state: &ShortcutState) -> Option<ShortcutErrorView> {
    match state.notice {
        Some(ShortcutError::Invalid) => Some(ShortcutErrorView::Invalid),
        Some(ShortcutError::InUse) => Some(ShortcutErrorView::Refused),
        None => state.failed.then_some(ShortcutErrorView::InUse),
    }
}

impl Default for AppearanceView {
    fn default() -> Self {
        AppearanceView {
            mode: Mode::Always,
            edge: Edge::Free,
            effect: Effect::Fade,
            rest_opacity_percent: 100,
            low_contrast: false,
            shortcut: None,
            shortcut_error: None,
            shape: Shape::Pill,
            shapes: SHAPES.to_vec(),
            shape_hint: false,
            week_ring: WeekRing::Solid,
        }
    }
}

/// Seção "Aparência" a partir do estado resolvido do notch.
pub fn appearance_view(
    mode: Mode,
    edge: Edge,
    effect: Effect,
    rest_opacity: f64,
    theme: &Theme,
) -> AppearanceView {
    AppearanceView {
        mode,
        edge,
        effect,
        rest_opacity_percent: (rest_opacity * 100.0).round() as u32,
        low_contrast: theme::low_contrast_at(theme, rest_opacity),
        shortcut: None,
        shortcut_error: None,
        shape: theme.shape,
        shapes: SHAPES.to_vec(),
        shape_hint: false,
        week_ring: WeekRing::Solid,
    }
}

/// Texto dos avisos de tema, agora na tela (antes itens 2a e 2b do menu).
pub fn warning_texts(warnings: &[ThemeWarning]) -> Vec<String> {
    warnings
        .iter()
        .map(|w| match w {
            ThemeWarning::ThemeInvalid(error) => {
                format!("Tema com erro ({error}): usando o padrão.")
            }
            ThemeWarning::LowContrast => {
                "Tema com contraste baixo: o texto pode ficar ilegível.".to_string()
            }
        })
        .collect()
}

pub fn build_view(
    version: &str,
    visible: bool,
    scale: f64,
    autostart: bool,
    warnings: &[ThemeWarning],
    update: Option<UpdateMenuItem>,
) -> SettingsView {
    let scale = placement::clamp_scale(scale);
    SettingsView {
        version: version.to_string(),
        visible,
        scale_percent: placement::scale_percent(scale),
        scale,
        default_scale: crate::preferences::DEFAULT_SCALE,
        can_grow: placement::scale_percent(scale) < placement::MAX_PERCENT,
        can_shrink: placement::scale_percent(scale) > placement::MIN_PERCENT,
        is_default_size: (scale - crate::preferences::DEFAULT_SCALE).abs() < 1e-9,
        fitted_percent: None,
        autostart,
        auto_update: true,
        hide_in_fullscreen: true,
        warnings: warning_texts(warnings),
        update: update.map(|u| UpdateView {
            label: u.label,
            enabled: u.enabled,
        }),
        providers: Vec::new(),
        preview: None,
        notch_providers: notch_provider_list(None),
        appearance: AppearanceView::default(),
    }
}

fn current_view<R: Runtime>(app: &AppHandle<R>) -> SettingsView {
    let warnings = app
        .try_state::<Mutex<NotchRuntime>>()
        .map(|rt| rt.lock().unwrap().warnings())
        .unwrap_or_default();
    let update = app
        .try_state::<UpdateRuntime>()
        .and_then(|rt| rt.machine.lock().unwrap().menu_item());
    let mut view = build_view(
        &app.package_info().version.to_string(),
        notch_window::is_visible(app),
        notch_window::current_scale(app),
        autostart::is_enabled(app),
        &warnings,
        update,
    );
    view.providers = providers::current_snapshots(app);
    if let Some(rt) = app.try_state::<Mutex<NotchRuntime>>() {
        let rt = rt.lock().unwrap();
        let v = rt.visibility();
        view.appearance =
            appearance_view(v.mode, v.edge, v.effect, v.rest_opacity, &rt.loaded.theme);
        view.appearance.shortcut = rt.prefs.shortcut.clone();
        view.auto_update = rt.prefs.auto_update_enabled();
        view.hide_in_fullscreen = rt.prefs.hide_in_fullscreen_enabled();
        let chosen = rt.form().chosen;
        view.appearance.shape = chosen;
        view.appearance.week_ring = rt.prefs.week_ring.unwrap_or_default();
        view.appearance.shape_hint = shape_hint(chosen, v.edge);
        view.fitted_percent = fitted_percent(rt.chosen_scale(), rt.scale());
        view.preview = Some(rt.preview_state());
        view.notch_providers = notch_provider_list(rt.prefs.notch_providers.as_deref());
    }
    if let Some(st) = app.try_state::<ShortcutRuntime>() {
        view.appearance.shortcut_error = shortcut_error_view(&st.lock().unwrap());
    }
    view
}

/// Percentual que está na tela quando ele é menor que o escolhido (spec 021).
fn fitted_percent(chosen: f64, drawn: f64) -> Option<u32> {
    let percent = placement::scale_percent(drawn);
    (percent < placement::scale_percent(chosen)).then_some(percent)
}

/// Aviso de forma desenhada de outro jeito: a Gota solta e, nas laterais,
/// as formas que ainda não têm versão vertical (spec 006; spec 014, FR-003).
fn shape_hint(chosen: Shape, edge: Edge) -> bool {
    placement::effective_shape(chosen, edge) != chosen
}

/// Avisa a tela (se estiver aberta) que algo mudou.
pub fn notify_changed<R: Runtime>(app: &AppHandle<R>) {
    if app.get_webview_window(SETTINGS_LABEL).is_some() {
        let _ = app.emit_to(SETTINGS_LABEL, SETTINGS_CHANGED_EVENT, current_view(app));
    }
}

/// Item "Configurações" do menu: abre a janela ou traz a existente para frente.
/// A criação roda numa tarefa à parte: criar um WebView2 de dentro do handler
/// do menu pode travar no Windows.
pub fn open<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(SETTINGS_LABEL) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move { create(&app) });
}

/// Tamanho de abertura da tela (spec 015, substitui o FR-001 da spec 008):
/// maior por causa da pré-visualização e redimensionável.
pub const WINDOW_SIZE: (f64, f64) = (900.0, 700.0);
/// Menor tamanho ao redimensionar: o da tela de antes (spec 008).
pub const MIN_WINDOW_SIZE: (f64, f64) = (720.0, 520.0);
/// Folga em volta da janela dentro da área de trabalho.
const WORK_MARGIN: f64 = 24.0;

/// Tamanho de abertura que cabe na área de trabalho (em px lógicos), para o
/// rodapé com Salvar e Descartar nunca ficar atrás da barra de tarefas.
/// Retorna também o mínimo, que encolhe junto quando a tela é menor que ele.
pub fn fit_window(work: Option<(f64, f64)>) -> ((f64, f64), (f64, f64)) {
    let Some((w, h)) = work.filter(|(w, h)| *w > 0.0 && *h > 0.0) else {
        return (WINDOW_SIZE, MIN_WINDOW_SIZE);
    };
    let (max_w, max_h) = ((w - WORK_MARGIN).max(1.0), (h - WORK_MARGIN).max(1.0));
    let size = (WINDOW_SIZE.0.min(max_w), WINDOW_SIZE.1.min(max_h));
    let min = (MIN_WINDOW_SIZE.0.min(size.0), MIN_WINDOW_SIZE.1.min(size.1));
    (size, min)
}

fn create<R: Runtime>(app: &AppHandle<R>) {
    // Dois cliques rápidos podem chegar aqui juntos.
    if app.get_webview_window(SETTINGS_LABEL).is_some() {
        return;
    }
    // A tela abre no monitor do cursor (o `.center()` usa o principal se não
    // achar); a medida vem da área de trabalho, sem a barra de tarefas.
    let work = app
        .cursor_position()
        .ok()
        .and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten())
        .map(|m| {
            let area = m.work_area().size.to_logical::<f64>(m.scale_factor());
            (area.width, area.height)
        });
    let (size, min) = fit_window(work);
    let built =
        WebviewWindowBuilder::new(app, SETTINGS_LABEL, WebviewUrl::App("settings.html".into()))
            .title("Configurações do AI Notch")
            .inner_size(size.0, size.1)
            // Spec 015: maior por causa da pré-visualização; redimensionável
            // para caber em telas pequenas, com o conteúdo rolando.
            .min_inner_size(min.0, min.1)
            .resizable(true)
            .maximizable(false)
            .minimizable(false)
            .center()
            .focused(true)
            .build();
    match built {
        Ok(window) => {
            // Fechar a janela no meio da gravação do atalho não pode deixar
            // o atalho solto (revisão de QA da história 2 da spec 004b). Os
            // eventos de janela chegam na thread principal, dona do notch.
            let app = app.clone();
            window.on_window_event(move |event| {
                if let tauri::WindowEvent::Destroyed = event
                    && let (Some(st), Some(mut reg)) = (
                        app.try_state::<ShortcutRuntime>(),
                        shortcut::registrar(&app),
                    )
                {
                    st.lock().unwrap().resume(&mut reg);
                }
            });
        }
        Err(error) => eprintln!("AI Notch: não foi possível abrir as Configurações ({error})"),
    }
}

#[tauri::command]
pub fn get_settings<R: Runtime>(app: AppHandle<R>) -> SettingsView {
    current_view(&app)
}

#[tauri::command]
pub fn set_notch_visible<R: Runtime>(app: AppHandle<R>, visible: bool) -> SettingsView {
    if notch_window::is_visible(&app) != visible {
        notch_window::toggle_visibility(&app);
    }
    current_view(&app)
}

/// `steps`: +1 aumenta, -1 diminui, 0 volta ao tamanho padrão (passos de 10%).
#[tauri::command]
pub fn change_size<R: Runtime>(app: AppHandle<R>, steps: i32) -> SettingsView {
    let scale = if steps == 0 {
        crate::preferences::DEFAULT_SCALE
    } else {
        placement::step_scale(notch_window::current_scale(&app), steps)
    };
    notch_window::apply_scale(&app, scale, true);
    current_view(&app)
}

/// Tamanho exato, usado pelo Cancelar (spec 008, contracts/settings-ipc.md).
#[tauri::command]
pub fn set_scale_exact<R: Runtime>(app: AppHandle<R>, scale: f64) -> SettingsView {
    notch_window::apply_scale(&app, exact_scale(scale), true);
    current_view(&app)
}

/// Escala dentro dos limites, com o mesmo arredondamento do arraste;
/// valor que não é número vale o padrão.
pub fn exact_scale(scale: f64) -> f64 {
    crate::placement::clamp_scale(scale)
}

/// Endereço fixo de cada link do Sobre. A tela só escolhe a chave, nunca
/// passa uma URL (spec 008, research.md R4).
pub fn policy_url(kind: &str) -> Option<&'static str> {
    match kind {
        "privacy" => Some("https://github.com/rodrigo-seixas/ai-notch/blob/main/PRIVACY.md"),
        "signing" => {
            Some("https://github.com/rodrigo-seixas/ai-notch#política-de-assinatura-de-código")
        }
        _ => None,
    }
}

/// Abre a política de privacidade ou a de assinatura no navegador padrão.
#[tauri::command]
pub fn open_policy_link(kind: String) -> Result<(), String> {
    let url = policy_url(&kind).ok_or_else(|| "link desconhecido".to_string())?;
    tauri_plugin_opener::open_url(url, None::<&str>)
        .map_err(|_| "não foi possível abrir o link".to_string())
}

#[tauri::command]
pub fn set_autostart<R: Runtime>(app: AppHandle<R>, enabled: bool) -> SettingsView {
    if autostart::is_enabled(&app) != enabled {
        autostart::toggle(&app);
    }
    current_view(&app)
}

/// Esconder com um app em tela cheia (spec 022): a próxima volta de
/// `fullscreen` aplica a escolha.
#[tauri::command]
pub fn set_hide_in_fullscreen<R: Runtime>(app: AppHandle<R>, enabled: bool) -> SettingsView {
    if let Some(runtime) = app.try_state::<Mutex<NotchRuntime>>() {
        let mut rt = runtime.lock().unwrap();
        let mut prefs = rt.prefs.clone();
        prefs.hide_in_fullscreen = Some(enabled);
        rt.update_prefs(prefs);
    }
    current_view(&app)
}

/// Modo "Sempre visível" ou "Escondido, aparece ao passar o mouse" (FR-001).
#[tauri::command]
pub fn set_visibility_mode<R: Runtime>(app: AppHandle<R>, mode: Mode) -> SettingsView {
    notch_window::set_visibility_mode(&app, mode);
    current_view(&app)
}

/// Efeito ao aparecer e sumir (FR-013).
#[tauri::command]
pub fn set_effect<R: Runtime>(app: AppHandle<R>, effect: Effect) -> SettingsView {
    notch_window::update_visibility(&app, |v| v.effect = Some(effect));
    current_view(&app)
}

/// Forma do notch (spec 006, FR-002): vale na hora, fecha o card de
/// detalhes e reencosta na borda (FR-003a).
#[tauri::command]
pub fn set_shape<R: Runtime>(app: AppHandle<R>, shape: Shape) -> SettingsView {
    notch_window::refit(&app, |rt| {
        let mut prefs = rt.prefs.clone();
        prefs.shape = Some(shape);
        rt.update_prefs(prefs);
    });
    current_view(&app)
}

/// Lista completa das IAs do notch, na ordem, para a tela (spec 016).
fn notch_provider_list(
    saved: Option<&[preferences::NotchProvider]>,
) -> Vec<preferences::NotchProvider> {
    preferences::notch_providers(saved)
        .into_iter()
        .map(|(id, shown)| preferences::NotchProvider {
            id: id.to_string(),
            shown,
        })
        .collect()
}

/// Lista recebida da tela, completada e sem repetição. Sem nenhuma IA
/// ligada, a escolha é recusada (`None`): o notch mostra ao menos uma.
pub fn accept_notch_providers(
    list: &[preferences::NotchProvider],
) -> Option<Vec<preferences::NotchProvider>> {
    let full = notch_provider_list(Some(list));
    full.iter().any(|p| p.shown).then_some(full)
}

/// Quais IAs aparecem e em que ordem (spec 016): vale na hora; as linhas
/// do notch são refeitas.
#[tauri::command]
pub fn set_notch_providers<R: Runtime>(
    app: AppHandle<R>,
    list: Vec<preferences::NotchProvider>,
) -> SettingsView {
    if let Some(full) = accept_notch_providers(&list) {
        // Linhas contadas com a lista nova antes do ajuste, e as duas
        // gravadas juntas: um ajuste só, sem estado intermediário (revisão
        // de QA da spec 016).
        let shown: Vec<&str> = full
            .iter()
            .filter(|p| p.shown)
            .map(|p| p.id.as_str())
            .collect();
        let rows = app
            .try_state::<providers::Providers>()
            .map(|p| {
                crate::provider::notch_rows(&p.snapshots(crate::claude::client::now_ms()), &shown)
            })
            .unwrap_or(1);
        notch_window::refit(&app, |rt| {
            let mut prefs = rt.prefs.clone();
            prefs.notch_providers = Some(full);
            rt.update_prefs(prefs);
            rt.rows = rows;
        });
        // Uma IA religada é lida já, sem esperar a volta do laço (spec 023).
        if let Some(p) = app.try_state::<providers::Providers>() {
            p.wake();
        }
    }
    current_view(&app)
}

/// Traço do anel da semana (spec 013): vale na hora.
#[tauri::command]
pub fn set_week_ring<R: Runtime>(app: AppHandle<R>, style: WeekRing) -> SettingsView {
    notch_window::refit(&app, |rt| {
        let mut prefs = rt.prefs.clone();
        prefs.week_ring = Some(style);
        rt.update_prefs(prefs);
    });
    current_view(&app)
}

/// Opacidade em repouso, de 30% a 100% em passos de 10% (FR-015).
#[tauri::command]
pub fn set_rest_opacity<R: Runtime>(app: AppHandle<R>, percent: f64) -> SettingsView {
    let opacity = preferences::round_rest_opacity(percent / 100.0);
    notch_window::update_visibility(&app, |v| v.rest_opacity = Some(opacity));
    current_view(&app)
}

/// Grava o atalho (spec 004b, FR-006 e FR-008). Texto fora das regras volta
/// com `invalid`; recusa do sistema volta com `in_use`, e o anterior fica.
#[tauri::command]
pub fn set_shortcut<R: Runtime>(app: AppHandle<R>, shortcut: String) -> SettingsView {
    let Some(next) = Shortcut::parse(&shortcut) else {
        if let (Some(st), Some(mut reg)) = (
            app.try_state::<ShortcutRuntime>(),
            shortcut::registrar(&app),
        ) {
            st.lock().unwrap().reject_invalid(&mut reg);
        }
        return current_view(&app);
    };
    if replace_shortcut(&app, Some(next)).is_ok() {
        save_shortcut(&app, Some(next.to_string()));
    }
    current_view(&app)
}

/// Remove o atalho e libera a combinação (FR-006).
#[tauri::command]
pub fn clear_shortcut<R: Runtime>(app: AppHandle<R>) -> SettingsView {
    let _ = replace_shortcut(&app, None);
    save_shortcut(&app, None);
    current_view(&app)
}

/// Solta o atalho enquanto a tela grava (research.md R3).
#[tauri::command]
pub fn pause_shortcut<R: Runtime>(app: AppHandle<R>) {
    if let (Some(st), Some(mut reg)) = (
        app.try_state::<ShortcutRuntime>(),
        shortcut::registrar(&app),
    ) {
        st.lock().unwrap().pause(&mut reg);
    }
}

/// Registra de novo o atalho salvo ao cancelar a gravação.
#[tauri::command]
pub fn resume_shortcut<R: Runtime>(app: AppHandle<R>) -> SettingsView {
    if let (Some(st), Some(mut reg)) = (
        app.try_state::<ShortcutRuntime>(),
        shortcut::registrar(&app),
    ) {
        st.lock().unwrap().resume(&mut reg);
    }
    current_view(&app)
}

fn replace_shortcut<R: Runtime>(
    app: &AppHandle<R>,
    next: Option<Shortcut>,
) -> Result<(), ShortcutError> {
    let (Some(st), Some(mut reg)) = (app.try_state::<ShortcutRuntime>(), shortcut::registrar(app))
    else {
        return Err(ShortcutError::InUse);
    };
    st.lock().unwrap().replace(&mut reg, next)
}

/// Liga ou desliga a busca automática de atualizações (spec 007, FR-005).
/// Ligar acorda o laço para verificar na hora.
#[tauri::command]
pub fn set_auto_update<R: Runtime>(app: AppHandle<R>, enabled: bool) -> SettingsView {
    let mut wake = false;
    if let Some(rt) = app.try_state::<Mutex<NotchRuntime>>() {
        let mut rt = rt.lock().unwrap();
        let (prefs, turned_on) = with_auto_update(&rt.prefs, enabled);
        wake = turned_on;
        rt.update_prefs(prefs);
    }
    if wake {
        update::wake(&app);
    }
    current_view(&app)
}

/// Preferências com a busca escolhida, e se ela acabou de ser ligada. Só a
/// passagem de desligada para ligada acorda o laço, para não somar uma
/// consulta logo depois de outra (revisão de QA da spec 007).
pub fn with_auto_update(
    prefs: &preferences::Preferences,
    enabled: bool,
) -> (preferences::Preferences, bool) {
    let turned_on = enabled && !prefs.auto_update_enabled();
    (
        preferences::Preferences {
            auto_update: Some(enabled),
            ..prefs.clone()
        },
        turned_on,
    )
}

fn save_shortcut<R: Runtime>(app: &AppHandle<R>, text: Option<String>) {
    if let Some(rt) = app.try_state::<Mutex<NotchRuntime>>() {
        let mut rt = rt.lock().unwrap();
        let prefs = preferences::Preferences {
            shortcut: text,
            ..rt.prefs.clone()
        };
        rt.update_prefs(prefs);
    }
}

#[tauri::command]
pub fn install_update<R: Runtime>(app: AppHandle<R>) -> SettingsView {
    update::start_install(&app);
    current_view(&app)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::ThemeError;

    #[test]
    fn view_reflects_size_limits_and_percent() {
        // O padrão (escala 1,15) aparece como 100% (pedido de 01/01/2027).
        let v = build_view("0.2.0", true, 1.15, true, &[], None);
        assert_eq!(v.scale_percent, 100);
        assert_eq!(v.default_scale, 1.15);
        assert!(v.can_grow && v.can_shrink && v.is_default_size);
        assert!(!build_view("0.2.0", true, 1.0, true, &[], None).is_default_size);
        let max = build_view("0.2.0", true, 2.5, true, &[], None);
        assert_eq!(max.scale_percent, 175);
        assert!(!max.can_grow && max.can_shrink && !max.is_default_size);
        let min = build_view("0.2.0", true, 0.1, true, &[], None);
        assert_eq!(min.scale_percent, 50);
        assert!(min.can_grow && !min.can_shrink);
        assert_eq!(
            build_view("0.2.0", true, 1.38, true, &[], None).scale_percent,
            120
        );
    }

    #[test]
    fn theme_warnings_become_readable_texts() {
        let texts = warning_texts(&[
            ThemeWarning::ThemeInvalid(ThemeError::NotFound),
            ThemeWarning::LowContrast,
        ]);
        assert_eq!(
            texts,
            vec![
                "Tema com erro (arquivo não encontrado): usando o padrão.".to_string(),
                "Tema com contraste baixo: o texto pode ficar ilegível.".to_string(),
            ]
        );
    }

    #[test]
    fn update_button_comes_from_the_update_state() {
        let v = build_view(
            "0.2.0",
            false,
            1.0,
            false,
            &[],
            Some(UpdateMenuItem {
                label: "Atualizar para v0.2.1".into(),
                enabled: true,
            }),
        );
        assert_eq!(
            v.update,
            Some(UpdateView {
                label: "Atualizar para v0.2.1".into(),
                enabled: true
            })
        );
        assert!(!v.visible && !v.autostart);
    }

    #[test]
    fn auto_update_choice_is_saved_and_only_turning_on_wakes_the_loop() {
        let start = preferences::Preferences::default();
        let (off, wake) = with_auto_update(&start, false);
        assert_eq!(off.auto_update, Some(false));
        assert!(!wake);
        // Gravado e lido de novo (reiniciar o app): continua desligada.
        let again: preferences::Preferences =
            serde_json::from_str(&serde_json::to_string(&off).unwrap()).unwrap();
        assert!(!again.auto_update_enabled());
        let (on, wake) = with_auto_update(&again, true);
        assert!(on.auto_update_enabled());
        assert!(wake, "desligada para ligada verifica na hora");
        let (_, wake) = with_auto_update(&on, true);
        assert!(!wake, "já ligada não pede outra consulta");
        let json = serde_json::to_value(build_view("0.9.0", true, 1.0, true, &[], None)).unwrap();
        assert_eq!(json["autoUpdate"], true);
    }

    #[test]
    fn exact_scale_stays_in_range_and_links_are_fixed() {
        assert_eq!(exact_scale(1.37), 1.37);
        assert_eq!(exact_scale(9.0), preferences::MAX_SCALE);
        assert_eq!(exact_scale(0.1), preferences::MIN_SCALE);
        assert_eq!(exact_scale(f64::NAN), crate::preferences::DEFAULT_SCALE);
        assert_eq!(WINDOW_SIZE, (900.0, 700.0));
        assert_eq!(MIN_WINDOW_SIZE, (720.0, 520.0));
        // Tela grande: o tamanho de abertura. Sem monitor: também.
        assert_eq!(
            fit_window(Some((1920.0, 1040.0))),
            (WINDOW_SIZE, MIN_WINDOW_SIZE)
        );
        assert_eq!(fit_window(None), (WINDOW_SIZE, MIN_WINDOW_SIZE));
        // 1366×768 em 125%: área de cerca de 1093×580 lógicos.
        assert_eq!(
            fit_window(Some((1093.0, 580.0))),
            ((900.0, 556.0), (720.0, 520.0))
        );
        // Área menor que o mínimo: o mínimo encolhe junto.
        assert_eq!(
            fit_window(Some((700.0, 500.0))),
            ((676.0, 476.0), (676.0, 476.0))
        );
        assert_eq!(
            policy_url("privacy"),
            Some("https://github.com/rodrigo-seixas/ai-notch/blob/main/PRIVACY.md")
        );
        assert_eq!(
            policy_url("signing"),
            Some("https://github.com/rodrigo-seixas/ai-notch#política-de-assinatura-de-código")
        );
        assert_eq!(policy_url("https://exemplo.com"), None);
        let json = serde_json::to_value(build_view("0.9.0", true, 1.37, true, &[], None)).unwrap();
        assert_eq!(json["scale"], 1.37);
    }

    #[test]
    fn view_uses_the_field_names_of_the_contract() {
        let json = serde_json::to_value(build_view("0.2.0", true, 1.0, true, &[], None)).unwrap();
        for key in [
            "version",
            "visible",
            "scalePercent",
            "defaultScale",
            "canGrow",
            "canShrink",
            "isDefaultSize",
            "autostart",
            "autoUpdate",
            "warnings",
            "update",
            "appearance",
        ] {
            assert!(json.get(key).is_some(), "falta {key}");
        }
        assert_eq!(json["appearance"]["mode"], "always");
        assert_eq!(json["appearance"]["edge"], "free");
    }

    #[test]
    fn appearance_shows_percent_and_warns_on_low_contrast() {
        let theme = theme::default_theme();
        let ok = appearance_view(Mode::Always, Edge::Free, Effect::Fade, 1.0, &theme);
        assert_eq!(ok.rest_opacity_percent, 100);
        assert!(!ok.low_contrast);
        let faint = appearance_view(Mode::Hover, Edge::Top, Effect::Slide, 0.3, &theme);
        assert_eq!(faint.rest_opacity_percent, 30);
        assert!(faint.low_contrast);
        let json = serde_json::to_value(faint).unwrap();
        assert_eq!(json["effect"], "slide");
        assert_eq!(json["restOpacityPercent"], 30);
        assert_eq!(json["lowContrast"], true);
    }

    #[test]
    fn rest_opacity_from_the_screen_is_rounded_and_limited() {
        assert_eq!(preferences::round_rest_opacity(64.0 / 100.0), 0.6);
        assert_eq!(preferences::round_rest_opacity(10.0 / 100.0), 0.3);
        assert_eq!(preferences::round_rest_opacity(150.0 / 100.0), 1.0);
        assert!(serde_json::from_str::<Effect>("\"explode\"").is_err());
        assert_eq!(
            serde_json::from_str::<Effect>("\"none\"").unwrap(),
            Effect::None
        );
    }

    #[test]
    fn visibility_mode_is_read_from_the_contract_names() {
        assert_eq!(
            serde_json::from_str::<Mode>("\"hover\"").unwrap(),
            Mode::Hover
        );
        assert_eq!(
            serde_json::from_str::<Mode>("\"always\"").unwrap(),
            Mode::Always
        );
        assert!(serde_json::from_str::<Mode>("\"zoom\"").is_err());
    }

    #[test]
    fn shortcut_fields_follow_the_ipc_contract() {
        let view = AppearanceView {
            shortcut: Some("Ctrl+Alt+N".into()),
            shortcut_error: Some(ShortcutErrorView::InUse),
            ..Default::default()
        };
        let json = serde_json::to_value(&view).unwrap();
        assert_eq!(json["shortcut"], "Ctrl+Alt+N");
        assert_eq!(json["shortcutError"], "in_use");
        let mut st = ShortcutState {
            failed: true,
            ..Default::default()
        };
        assert_eq!(shortcut_error_view(&st), Some(ShortcutErrorView::InUse));
        st.notice = Some(ShortcutError::InUse);
        assert_eq!(
            serde_json::to_value(shortcut_error_view(&st)).unwrap(),
            "refused"
        );
        st.notice = Some(ShortcutError::Invalid);
        assert_eq!(
            serde_json::to_value(shortcut_error_view(&st)).unwrap(),
            "invalid"
        );
        let empty = serde_json::to_value(AppearanceView::default()).unwrap();
        assert!(empty["shortcut"].is_null() && empty["shortcutError"].is_null());
    }

    #[test]
    fn week_ring_field_follows_the_ipc_contract() {
        let json = serde_json::to_value(AppearanceView {
            week_ring: WeekRing::Dotted,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(json["weekRing"], "dotted");
        assert_eq!(
            serde_json::to_value(AppearanceView::default()).unwrap()["weekRing"],
            "solid"
        );
    }

    #[test]
    fn shape_fields_follow_the_ipc_contract() {
        let json = serde_json::to_value(AppearanceView {
            shape: Shape::Card,
            shape_hint: true,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(json["shape"], "card");
        assert_eq!(json["shapeHint"], true);
        assert_eq!(
            json["shapes"],
            serde_json::json!([
                { "id": "pill", "name": "Pílula" },
                { "id": "card", "name": "Cartão" },
                { "id": "drop", "name": "Gota" },
                { "id": "punch", "name": "Furo na tela" },
                { "id": "split", "name": "Dividido" },
                { "id": "liquid", "name": "Líquido" }
            ])
        );
        // Sem escolha do usuário, a forma do tema.
        let mut theme = theme::default_theme();
        theme.shape = Shape::Card;
        assert_eq!(
            appearance_view(Mode::Always, Edge::Top, Effect::Fade, 1.0, &theme).shape,
            Shape::Card
        );
    }

    #[test]
    fn notch_provider_choice_is_completed_and_needs_one_shown() {
        use preferences::NotchProvider as P;
        let p = |id: &str, shown| P {
            id: id.into(),
            shown,
        };
        assert_eq!(
            accept_notch_providers(&[p("grok", true), p("claude", false)]),
            Some(vec![
                p("grok", true),
                p("claude", false),
                p("codex", true),
                p("copilot", true),
                p("gemini", true)
            ])
        );
        assert_eq!(
            accept_notch_providers(&[
                p("claude", false),
                p("codex", false),
                p("grok", false),
                p("copilot", false),
                p("gemini", false)
            ]),
            None
        );
        let view = build_view("0.16.0", true, 1.0, false, &[], None);
        assert_eq!(
            serde_json::to_value(&view.notch_providers).unwrap(),
            serde_json::json!([
                {"id": "claude", "shown": true},
                {"id": "codex", "shown": true},
                {"id": "grok", "shown": true},
                {"id": "copilot", "shown": true},
                {"id": "gemini", "shown": true}
            ])
        );
    }

    #[test]
    fn shape_hint_warns_about_shapes_drawn_as_a_pill() {
        assert!(shape_hint(Shape::Drop, Edge::Free));
        assert!(!shape_hint(Shape::Drop, Edge::Top));
        for shape in [Shape::Drop, Shape::Punch, Shape::Split, Shape::Liquid] {
            // Spec 016: na lateral, todas as formas valem.
            assert!(!shape_hint(shape, Edge::Left) && !shape_hint(shape, Edge::Right));
            assert!(!shape_hint(shape, Edge::Bottom));
        }
        assert!(!shape_hint(Shape::Card, Edge::Left));
        assert!(!shape_hint(Shape::Pill, Edge::Right));
    }

    #[test]
    fn the_screen_says_when_the_notch_was_reduced_to_fit() {
        // Spec 021, FR-003.
        assert_eq!(fitted_percent(1.15, 1.15), None);
        assert_eq!(fitted_percent(2.01, 1.495), Some(130));
        // Diferença que não muda o número mostrado não vira aviso.
        assert_eq!(fitted_percent(1.15, 1.149), None);
    }
}
