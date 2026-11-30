//! Da `daemon.hello` + quello che c'è sul PC allo stato mostrato dalla UI.

use super::status::{evaluate, Health, Probe};
use crate::error::AppError;
use crate::vpnd::ServiceInfo;

fn hello(version: &str) -> Result<ServiceInfo, AppError> {
    Ok(ServiceInfo { protocol: shared_proto::PROTOCOL_VERSION, version: version.into(), platform: "linux".into() })
}

fn appimage() -> Probe {
    Probe { bundled: Some("0.2.0".into()), can_elevate: true, can_relaunch: true, ..Probe::default() }
}

#[test]
fn servizio_assente_si_puo_installare() {
    let s = evaluate(&Err(AppError::new("service_unavailable")), &appimage());
    assert_eq!(s.state, Health::Missing);
    assert!(s.can_install && !s.can_uninstall && !s.can_relaunch);
    assert_eq!(s.error.unwrap().code, "service_unavailable");
}

#[test]
fn pronto_o_da_aggiornare_secondo_la_versione() {
    let p = appimage();
    assert_eq!(evaluate(&hello("0.2.0"), &p).state, Health::Ready);
    let old = evaluate(&hello("0.1.0"), &p);
    assert_eq!((old.state, old.installed.as_deref(), old.bundled.as_deref()), (Health::Outdated, Some("0.1.0"), Some("0.2.0")));
    // Più nuovo di quello dell'app (es. dal .deb): non si torna indietro.
    assert_eq!(evaluate(&hello("0.3.0"), &p).state, Health::Ready);
    // Build senza servizio dentro: conta solo che risponda.
    let dev = Probe::default();
    let s = evaluate(&hello("0.1.0"), &dev);
    assert_eq!(s.state, Health::Ready);
    assert!(!s.can_install);
}

#[test]
fn protocollo_diverso_e_da_aggiornare() {
    let mut other = hello("0.2.0").unwrap();
    other.protocol += 1;
    assert_eq!(evaluate(&Ok(other), &appimage()).state, Health::Outdated);
    assert_eq!(evaluate(&Err(AppError::new("protocol_mismatch")), &appimage()).state, Health::Outdated);
}

#[test]
fn permessi_gruppo_e_nuovo_accesso() {
    let denied = Err(AppError::new("service_permission"));
    assert_eq!(evaluate(&denied, &appimage()).state, Health::NoAccess);
    let member = Probe { member: true, ..appimage() };
    let s = evaluate(&denied, &member);
    assert_eq!(s.state, Health::Relogin);
    assert!(s.can_relaunch);
    let no_sg = Probe { can_relaunch: false, ..member };
    assert!(!evaluate(&denied, &no_sg).can_relaunch);
    assert_eq!(evaluate(&Err(AppError::new("not_authorized")), &appimage()).state, Health::NoAccess);
}

#[test]
fn disinstallabile_solo_se_installato_dall_app() {
    let mine = Probe { self_installed: true, ..appimage() };
    assert!(evaluate(&hello("0.2.0"), &mine).can_uninstall);
    let no_elevate = Probe { can_elevate: false, ..mine };
    let s = evaluate(&hello("0.2.0"), &no_elevate);
    assert!(!s.can_uninstall && !s.can_install);
    assert_eq!(evaluate(&Err(AppError::new("invalid_response")), &appimage()).state, Health::Error);
}
