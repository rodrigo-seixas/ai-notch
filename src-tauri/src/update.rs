//! Atualização automática (spec 001, história 2).
//!
//! A lógica fica separada da chamada ao plugin: `UpdateMachine` e `Schedule`
//! são puras e testadas sem rede; `spawn_loop` e `start_install` só ligam
//! essa lógica ao `tauri-plugin-updater`, à tela de Configurações e às notificações.
//! Modelo: `specs/001-installable-skeleton/data-model.md` (Estado da atualização).

use std::sync::Mutex;
use std::time::Duration;

use semver::Version;
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_updater::UpdaterExt;

use crate::tray;

/// Regra única de versão (FR-013): só uma versão estritamente maior que a
/// instalada é atualização. É a mesma função passada ao plugin como
/// `version_comparator`, para que os testes cubram o comportamento real.
pub fn is_newer(installed: &Version, candidate: &Version) -> bool {
    candidate > installed
}

/// Por que um download falhou. Os detalhes técnicos nunca vão para a tela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FailReason {
    Download,
    Signature,
    Timeout,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateState {
    Idle,
    Checking,
    Available(Version),
    Downloading(Version),
    Installing(Version),
    Failed(Version, FailReason),
}

/// Resultado de uma verificação no `latest.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckOutcome {
    Found(Version),
    NoUpdate,
    /// Rede, HTTP 404, `latest.json` malformado ou timeout.
    Failed,
}

/// Efeito visível que a máquina pede para a camada do Tauri executar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    NotifyAvailable(Version),
    NotifyFailed(Version),
    RefreshMenu,
}

/// Item dinâmico do menu para cada estado (contracts/tray-menu.md).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateMenuItem {
    pub label: String,
    pub enabled: bool,
}

#[derive(Debug)]
pub struct UpdateMachine {
    installed: Version,
    state: UpdateState,
    checking: bool,
}

impl UpdateMachine {
    pub fn new(installed: Version) -> Self {
        Self {
            installed,
            state: UpdateState::Idle,
            checking: false,
        }
    }

    #[cfg(test)]
    pub fn state(&self) -> &UpdateState {
        &self.state
    }

    /// Começa uma verificação. Devolve `false` se já há uma em andamento ou se
    /// um download/instalação está rodando: nunca há duas ao mesmo tempo.
    pub fn begin_check(&mut self) -> bool {
        if self.checking
            || matches!(
                self.state,
                UpdateState::Downloading(_) | UpdateState::Installing(_)
            )
        {
            return false;
        }
        self.checking = true;
        if self.state == UpdateState::Idle {
            self.state = UpdateState::Checking;
        }
        true
    }

    /// Aplica o resultado de uma verificação. Em `Available`/`Failed`, a
    /// verificação periódica só muda algo se achar uma versão maior que o alvo.
    pub fn finish_check(&mut self, outcome: CheckOutcome) -> Vec<Effect> {
        self.checking = false;
        let found = match outcome {
            CheckOutcome::Found(v) if is_newer(&self.installed, &v) => Some(v),
            _ => None,
        };
        match (&self.state, found) {
            (UpdateState::Checking, Some(v)) => {
                self.state = UpdateState::Available(v.clone());
                vec![Effect::NotifyAvailable(v), Effect::RefreshMenu]
            }
            (UpdateState::Checking, None) => {
                self.state = UpdateState::Idle;
                vec![]
            }
            (UpdateState::Available(target) | UpdateState::Failed(target, _), Some(v))
                if v > *target =>
            {
                self.state = UpdateState::Available(v.clone());
                vec![Effect::NotifyAvailable(v), Effect::RefreshMenu]
            }
            _ => vec![],
        }
    }

    /// Clique em "Atualizar para v{nova}". Em `Failed`, tenta de novo direto.
    /// Devolve a versão a baixar, ou `None` se o clique não vale no estado atual.
    pub fn click_update(&mut self) -> Option<Version> {
        match &self.state {
            UpdateState::Available(v) | UpdateState::Failed(v, _) => {
                let v = v.clone();
                self.state = UpdateState::Downloading(v.clone());
                Some(v)
            }
            _ => None,
        }
    }

    /// Fim do download. Sucesso leva a `Installing` (o instalador encerra o
    /// app); falha leva a `Failed` sem trocar a versão instalada.
    pub fn finish_download(&mut self, result: Result<(), FailReason>) -> Vec<Effect> {
        let UpdateState::Downloading(v) = &self.state else {
            return vec![];
        };
        let v = v.clone();
        match result {
            Ok(()) => {
                self.state = UpdateState::Installing(v);
                vec![Effect::RefreshMenu]
            }
            Err(reason) => {
                self.state = UpdateState::Failed(v.clone(), reason);
                vec![Effect::NotifyFailed(v), Effect::RefreshMenu]
            }
        }
    }

    pub fn menu_item(&self) -> Option<UpdateMenuItem> {
        match &self.state {
            UpdateState::Idle | UpdateState::Checking => None,
            UpdateState::Available(v) | UpdateState::Failed(v, _) => Some(UpdateMenuItem {
                label: format!("Atualizar para v{v}"),
                enabled: true,
            }),
            UpdateState::Downloading(v) | UpdateState::Installing(v) => Some(UpdateMenuItem {
                label: format!("Atualizando para v{v}…"),
                enabled: false,
            }),
        }
    }
}

/// Intervalos e tempos limite (data-model.md, Agendamento). Injetáveis para teste.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schedule {
    pub after_success: Duration,
    pub after_failure: Duration,
    pub check_timeout: Duration,
    pub download_timeout: Duration,
}

impl Default for Schedule {
    fn default() -> Self {
        Self {
            after_success: Duration::from_secs(6 * 60 * 60),
            after_failure: Duration::from_secs(15 * 60),
            check_timeout: Duration::from_secs(30),
            download_timeout: Duration::from_secs(10 * 60),
        }
    }
}

/// Começo de uma volta do laço (spec 007, research.md R6): com a busca
/// desligada, nenhuma consulta começa e a máquina não muda.
pub fn begin_turn(machine: &mut UpdateMachine, auto_update: bool) -> bool {
    auto_update && machine.begin_check()
}

impl Schedule {
    /// Espera até a próxima verificação. Uma verificação pulada (porque havia
    /// outra ou um download em andamento) é tentada de novo como após falha.
    pub fn next_delay(&self, outcome: Option<&CheckOutcome>) -> Duration {
        match outcome {
            Some(CheckOutcome::Found(_)) | Some(CheckOutcome::NoUpdate) => self.after_success,
            Some(CheckOutcome::Failed) | None => self.after_failure,
        }
    }
}

/// Textos das notificações (contracts/tray-menu.md).
pub fn notification_text(effect: &Effect, installed: &Version) -> Option<(String, String)> {
    match effect {
        Effect::NotifyAvailable(v) => Some((
            format!("AI Notch v{v} disponível"),
            "Clique no ícone da bandeja, abra \"Configurações\" e clique em \"Atualizar\"."
                .to_string(),
        )),
        Effect::NotifyFailed(v) => Some((
            format!("Não foi possível atualizar para v{v}"),
            format!(
                "A versão v{installed} continua funcionando. Tente de novo pela tela de Configurações."
            ),
        )),
        Effect::RefreshMenu => None,
    }
}

// ---------------------------------------------------------------------------
// Ligação com o Tauri (sem lógica de decisão: tudo acima é testado).
// ---------------------------------------------------------------------------

pub struct UpdateRuntime {
    pub machine: Mutex<UpdateMachine>,
    pub schedule: Schedule,
    /// Atualização encontrada na última verificação, pronta para baixar.
    pending: Mutex<Option<tauri_plugin_updater::Update>>,
    /// Acorda o laço quando o usuário liga a busca (spec 007).
    wake: tokio::sync::Notify,
}

impl UpdateRuntime {
    pub fn new(installed: Version, schedule: Schedule) -> Self {
        Self {
            machine: Mutex::new(UpdateMachine::new(installed)),
            schedule,
            pending: Mutex::new(None),
            wake: tokio::sync::Notify::new(),
        }
    }
}

fn installed_version<R: Runtime>(app: &AppHandle<R>) -> Version {
    app.package_info().version.clone()
}

fn apply_effects<R: Runtime>(app: &AppHandle<R>, effects: &[Effect]) {
    let installed = installed_version(app);
    for effect in effects {
        if let Some((title, body)) = notification_text(effect, &installed) {
            // Notificação é melhor esforço: se o Windows bloquear, o botão nas Configurações basta.
            let _ = app.notification().builder().title(title).body(body).show();
        }
    }
    if effects.contains(&Effect::RefreshMenu) {
        tray::refresh(app);
    }
}

async fn check_once<R: Runtime>(
    app: &AppHandle<R>,
    rt: &UpdateRuntime,
) -> (CheckOutcome, Option<tauri_plugin_updater::Update>) {
    let updater = app
        .updater_builder()
        .version_comparator(|installed, remote| is_newer(&installed, &remote.version))
        .timeout(rt.schedule.check_timeout)
        .build();
    let Ok(updater) = updater else {
        return (CheckOutcome::Failed, None);
    };
    match updater.check().await {
        Ok(Some(update)) => match Version::parse(&update.version) {
            Ok(v) => (CheckOutcome::Found(v), Some(update)),
            Err(_) => (CheckOutcome::Failed, None),
        },
        Ok(None) => (CheckOutcome::NoUpdate, None),
        Err(_) => (CheckOutcome::Failed, None),
    }
}

/// Laço de verificação: ao abrir, 6 h após sucesso e 15 min após falha (FR-008).
pub fn spawn_loop<R: Runtime>(app: AppHandle<R>) {
    tauri::async_runtime::spawn(async move {
        loop {
            let rt = app.state::<UpdateRuntime>();
            let started = begin_turn(&mut rt.machine.lock().unwrap(), auto_update_enabled(&app));
            let outcome = if started {
                let (outcome, update) = check_once(&app, &rt).await;
                let effects = rt.machine.lock().unwrap().finish_check(outcome.clone());
                // Só guarda a atualização quando a máquina adotou a versão como
                // novo alvo; assim o clique sempre baixa a versão mostrada nas Configurações.
                if effects
                    .iter()
                    .any(|e| matches!(e, Effect::NotifyAvailable(_)))
                {
                    *rt.pending.lock().unwrap() = update;
                }
                apply_effects(&app, &effects);
                Some(outcome)
            } else {
                None
            };
            let delay = rt.schedule.next_delay(outcome.as_ref());
            tokio::select! {
                _ = tokio::time::sleep(delay) => {}
                _ = rt.wake.notified() => {}
            }
        }
    });
}

/// Preferência de busca automática (spec 007, FR-005 e FR-006).
fn auto_update_enabled<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.try_state::<Mutex<crate::notch_window::NotchRuntime>>()
        .map(|rt| rt.lock().unwrap().prefs.auto_update_enabled())
        .unwrap_or(true)
}

/// Busca ligada pelo usuário: verifica na hora, sem esperar o intervalo.
pub fn wake<R: Runtime>(app: &AppHandle<R>) {
    if let Some(rt) = app.try_state::<UpdateRuntime>() {
        rt.wake.notify_one();
    }
}

/// Clique em "Atualizar para v{nova}" (FR-010, FR-011, FR-012).
pub fn start_install<R: Runtime>(app: &AppHandle<R>) {
    let rt = app.state::<UpdateRuntime>();
    let Some(target) = rt.machine.lock().unwrap().click_update() else {
        return;
    };
    apply_effects(app, &[Effect::RefreshMenu]);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let rt = app.state::<UpdateRuntime>();
        let update = rt.pending.lock().unwrap().clone();
        let result = match update {
            Some(mut update) if Version::parse(&update.version).ok() == Some(target) => {
                update.timeout = None;
                let download = update.download_and_install(|_, _| {}, || {});
                match tokio::time::timeout(rt.schedule.download_timeout, download).await {
                    // No Windows o instalador encerra o app e o reabre na versão nova.
                    Ok(Ok(())) => Ok(()),
                    Ok(Err(tauri_plugin_updater::Error::Minisign(_)))
                    | Ok(Err(tauri_plugin_updater::Error::Base64(_)))
                    | Ok(Err(tauri_plugin_updater::Error::SignatureUtf8(_))) => {
                        Err(FailReason::Signature)
                    }
                    Ok(Err(_)) => Err(FailReason::Download),
                    Err(_) => Err(FailReason::Timeout),
                }
            }
            _ => Err(FailReason::Download),
        };
        let effects = rt.machine.lock().unwrap().finish_download(result);
        apply_effects(&app, &effects);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    fn machine() -> UpdateMachine {
        UpdateMachine::new(v("0.1.0"))
    }

    fn available(m: &mut UpdateMachine, ver: &str) {
        assert!(m.begin_check());
        m.finish_check(CheckOutcome::Found(v(ver)));
        assert_eq!(m.state(), &UpdateState::Available(v(ver)));
    }

    // --- T016: regra de versão (FR-013) ---

    #[test]
    fn only_strictly_greater_versions_are_updates() {
        assert!(is_newer(&v("0.1.0"), &v("0.1.1")));
        assert!(is_newer(&v("0.1.0"), &v("1.0.0")));
        assert!(!is_newer(&v("0.1.0"), &v("0.1.0")));
        assert!(!is_newer(&v("0.2.0"), &v("0.1.9")));
        assert!(!is_newer(&v("0.1.0"), &v("0.1.0-beta.1")));
    }

    #[test]
    fn equal_or_lower_version_never_becomes_available() {
        for ver in ["0.1.0", "0.0.9"] {
            let mut m = machine();
            assert!(m.begin_check());
            assert!(m.finish_check(CheckOutcome::Found(v(ver))).is_empty());
            assert_eq!(m.state(), &UpdateState::Idle);
        }
    }

    // --- T015: máquina de estados ---

    #[test]
    fn turned_off_never_starts_a_check_and_leaves_the_machine_alone() {
        let mut m = UpdateMachine::new(v("0.9.0"));
        // Primeira volta (ao abrir) e várias seguintes, com a busca desligada.
        for _ in 0..5 {
            assert!(!begin_turn(&mut m, false));
            assert_eq!(m.state(), &UpdateState::Idle);
        }
        // Ligada: uma consulta começa, e nunca duas ao mesmo tempo.
        assert!(begin_turn(&mut m, true));
        assert!(!begin_turn(&mut m, true));
    }

    #[test]
    fn check_without_newer_version_returns_to_idle() {
        let mut m = machine();
        assert!(m.begin_check());
        assert_eq!(m.state(), &UpdateState::Checking);
        assert!(m.finish_check(CheckOutcome::NoUpdate).is_empty());
        assert_eq!(m.state(), &UpdateState::Idle);
    }

    #[test]
    fn newer_version_goes_to_available_and_notifies_once() {
        let mut m = machine();
        assert!(m.begin_check());
        let effects = m.finish_check(CheckOutcome::Found(v("0.1.1")));
        assert_eq!(
            effects,
            vec![Effect::NotifyAvailable(v("0.1.1")), Effect::RefreshMenu]
        );
        // Verificação periódica achando a mesma versão: nada visível.
        assert!(m.begin_check());
        assert!(m.finish_check(CheckOutcome::Found(v("0.1.1"))).is_empty());
        assert_eq!(m.state(), &UpdateState::Available(v("0.1.1")));
    }

    #[test]
    fn failed_check_is_silent_and_returns_to_idle() {
        // Rede, HTTP 404, latest.json malformado e timeout chegam todos como Failed.
        let mut m = machine();
        assert!(m.begin_check());
        assert!(m.finish_check(CheckOutcome::Failed).is_empty());
        assert_eq!(m.state(), &UpdateState::Idle);
    }

    #[test]
    fn click_downloads_then_installs() {
        let mut m = machine();
        available(&mut m, "0.1.1");
        assert_eq!(m.click_update(), Some(v("0.1.1")));
        assert_eq!(m.state(), &UpdateState::Downloading(v("0.1.1")));
        assert_eq!(m.finish_download(Ok(())), vec![Effect::RefreshMenu]);
        assert_eq!(m.state(), &UpdateState::Installing(v("0.1.1")));
    }

    #[test]
    fn download_signature_or_timeout_failure_goes_to_failed_and_notifies() {
        for reason in [
            FailReason::Download,
            FailReason::Signature,
            FailReason::Timeout,
        ] {
            let mut m = machine();
            available(&mut m, "0.1.1");
            m.click_update();
            let effects = m.finish_download(Err(reason.clone()));
            assert_eq!(
                effects,
                vec![Effect::NotifyFailed(v("0.1.1")), Effect::RefreshMenu]
            );
            assert_eq!(m.state(), &UpdateState::Failed(v("0.1.1"), reason));
        }
    }

    #[test]
    fn click_in_failed_goes_straight_to_downloading() {
        let mut m = machine();
        available(&mut m, "0.1.1");
        m.click_update();
        m.finish_download(Err(FailReason::Download));
        assert_eq!(m.click_update(), Some(v("0.1.1")));
        assert_eq!(m.state(), &UpdateState::Downloading(v("0.1.1")));
    }

    #[test]
    fn periodic_check_in_available_or_failed_keeps_item_and_switches_to_higher_version() {
        let mut m = machine();
        available(&mut m, "0.1.1");
        assert!(m.begin_check());
        assert!(m.finish_check(CheckOutcome::Failed).is_empty());
        assert_eq!(m.state(), &UpdateState::Available(v("0.1.1")));

        m.click_update();
        m.finish_download(Err(FailReason::Download));
        assert!(m.begin_check());
        assert!(m.finish_check(CheckOutcome::NoUpdate).is_empty());
        assert!(matches!(m.state(), UpdateState::Failed(..)));

        assert!(m.begin_check());
        let effects = m.finish_check(CheckOutcome::Found(v("0.1.2")));
        assert_eq!(
            effects,
            vec![Effect::NotifyAvailable(v("0.1.2")), Effect::RefreshMenu]
        );
        assert_eq!(m.state(), &UpdateState::Available(v("0.1.2")));
    }

    #[test]
    fn no_parallel_check_and_no_check_while_downloading_or_installing() {
        let mut m = machine();
        assert!(m.begin_check());
        assert!(!m.begin_check());
        m.finish_check(CheckOutcome::Found(v("0.1.1")));
        m.click_update();
        assert!(!m.begin_check());
        m.finish_download(Ok(()));
        assert!(!m.begin_check());
    }

    #[test]
    fn click_is_ignored_when_there_is_nothing_to_install() {
        let mut m = machine();
        assert_eq!(m.click_update(), None);
        assert!(m.finish_download(Ok(())).is_empty());
        assert_eq!(m.state(), &UpdateState::Idle);
    }

    // --- T016a: agendamento e tempos limite ---

    #[test]
    fn default_schedule_matches_data_model() {
        let s = Schedule::default();
        assert_eq!(s.after_success, Duration::from_secs(6 * 3600));
        assert_eq!(s.after_failure, Duration::from_secs(15 * 60));
        assert_eq!(s.check_timeout, Duration::from_secs(30));
        assert_eq!(s.download_timeout, Duration::from_secs(600));
    }

    #[test]
    fn next_check_is_6h_after_success_and_15min_after_failure() {
        let s = Schedule::default();
        assert_eq!(s.next_delay(Some(&CheckOutcome::NoUpdate)), s.after_success);
        assert_eq!(
            s.next_delay(Some(&CheckOutcome::Found(v("0.1.1")))),
            s.after_success
        );
        assert_eq!(s.next_delay(Some(&CheckOutcome::Failed)), s.after_failure);
        assert_eq!(s.next_delay(None), s.after_failure);
    }

    #[test]
    fn injected_schedule_is_used() {
        let s = Schedule {
            after_success: Duration::from_millis(3),
            after_failure: Duration::from_millis(1),
            check_timeout: Duration::from_millis(2),
            download_timeout: Duration::from_millis(4),
        };
        assert_eq!(
            s.next_delay(Some(&CheckOutcome::NoUpdate)),
            Duration::from_millis(3)
        );
        assert_eq!(
            s.next_delay(Some(&CheckOutcome::Failed)),
            Duration::from_millis(1)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn download_timeout_is_enforced_with_fake_clock() {
        let s = Schedule::default();
        let never = std::future::pending::<()>();
        let r = tokio::time::timeout(s.download_timeout, never).await;
        assert!(r.is_err());
    }

    // --- T017: item dinâmico do menu e notificações ---

    #[test]
    fn menu_item_per_state() {
        let mut m = machine();
        assert_eq!(m.menu_item(), None);
        m.begin_check();
        assert_eq!(m.menu_item(), None);
        m.finish_check(CheckOutcome::Found(v("0.1.1")));
        assert_eq!(
            m.menu_item(),
            Some(UpdateMenuItem {
                label: "Atualizar para v0.1.1".into(),
                enabled: true
            })
        );
        m.click_update();
        assert_eq!(
            m.menu_item(),
            Some(UpdateMenuItem {
                label: "Atualizando para v0.1.1…".into(),
                enabled: false
            })
        );
        m.finish_download(Ok(()));
        assert_eq!(m.menu_item().map(|i| i.enabled), Some(false));
    }

    #[test]
    fn menu_item_in_failed_allows_retry() {
        let mut m = machine();
        available(&mut m, "0.1.1");
        m.click_update();
        m.finish_download(Err(FailReason::Timeout));
        assert_eq!(
            m.menu_item(),
            Some(UpdateMenuItem {
                label: "Atualizar para v0.1.1".into(),
                enabled: true
            })
        );
    }

    #[test]
    fn notification_texts_match_contract() {
        let installed = v("0.1.0");
        assert_eq!(
            notification_text(&Effect::NotifyAvailable(v("0.1.1")), &installed),
            Some((
                "AI Notch v0.1.1 disponível".into(),
                "Clique no ícone da bandeja, abra \"Configurações\" e clique em \"Atualizar\"."
                    .into()
            ))
        );
        assert_eq!(
            notification_text(&Effect::NotifyFailed(v("0.1.1")), &installed),
            Some((
                "Não foi possível atualizar para v0.1.1".into(),
                "A versão v0.1.0 continua funcionando. Tente de novo pela tela de Configurações."
                    .into()
            ))
        );
        assert_eq!(notification_text(&Effect::RefreshMenu, &installed), None);
    }
}
