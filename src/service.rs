#[cfg(windows)]
mod windows {
    use std::{ffi::OsString, time::Duration};
    use windows_service::{
        define_windows_service,
        service::{
            ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus,
            ServiceType,
        },
        service_control_handler::{self, ServiceControlHandlerResult},
        service_dispatcher,
    };

    const SERVICE_NAME: &str = "IISMGR";
    define_windows_service!(ffi_service_main, service_main);

    pub fn run_service() -> anyhow::Result<()> {
        service_dispatcher::start(SERVICE_NAME, ffi_service_main)?;
        Ok(())
    }

    fn service_main(_arguments: Vec<OsString>) {
        if let Err(error) = run_service_inner() {
            tracing::error!(%error, "IISMGR service terminated with an error");
        }
    }

    fn run_service_inner() -> anyhow::Result<()> {
        let (shutdown_tx, mut shutdown_rx) = tokio::sync::watch::channel(false);
        let handler =
            service_control_handler::register(SERVICE_NAME, move |control| match control {
                ServiceControl::Stop => {
                    let _ = shutdown_tx.send(true);
                    ServiceControlHandlerResult::NoError
                }
                ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
                _ => ServiceControlHandlerResult::NotImplemented,
            })?;

        handler.set_service_status(ServiceStatus {
            service_type: ServiceType::OWN_PROCESS,
            current_state: ServiceState::Running,
            controls_accepted: ServiceControlAccept::STOP,
            exit_code: ServiceExitCode::Win32(0),
            checkpoint: 0,
            wait_hint: Duration::default(),
            process_id: None,
        })?;

        let config = std::env::current_exe()?
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .join("config\\iismgr.json");
        let runtime = tokio::runtime::Runtime::new()?;
        runtime.block_on(async {
            tokio::select! {
                result = crate::host::run(config) => result,
                _ = shutdown_rx.changed() => Ok(()),
            }
        })?;

        handler.set_service_status(ServiceStatus {
            service_type: ServiceType::OWN_PROCESS,
            current_state: ServiceState::Stopped,
            controls_accepted: ServiceControlAccept::empty(),
            exit_code: ServiceExitCode::Win32(0),
            checkpoint: 0,
            wait_hint: Duration::default(),
            process_id: None,
        })?;
        Ok(())
    }

    pub fn install() -> anyhow::Result<()> {
        use windows_service::{
            service::{ServiceAccess, ServiceInfo, ServiceStartType},
            service_manager::{ServiceManager, ServiceManagerAccess},
        };
        let exe = std::env::current_exe()?;
        let manager =
            ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CREATE_SERVICE)?;
        if manager
            .open_service(SERVICE_NAME, ServiceAccess::CHANGE_CONFIG)
            .is_ok()
        {
            return Ok(());
        }
        manager.create_service(
            &ServiceInfo {
                name: OsString::from(SERVICE_NAME),
                display_name: OsString::from("IISMGR Web Hosting Service"),
                service_type: ServiceType::OWN_PROCESS,
                start_type: ServiceStartType::AutoStart,
                error_control: windows_service::service::ServiceErrorControl::Normal,
                executable_path: exe,
                launch_arguments: vec![OsString::from("service")],
                dependencies: vec![],
                account_name: None,
                account_password: None,
            },
            ServiceAccess::QUERY_STATUS,
        )?;
        Ok(())
    }

    pub fn uninstall() -> anyhow::Result<()> {
        use windows_service::{
            service::ServiceAccess,
            service_manager::{ServiceManager, ServiceManagerAccess},
        };
        let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)?;
        let service = manager.open_service(SERVICE_NAME, ServiceAccess::DELETE)?;
        service.delete()?;
        Ok(())
    }

    pub fn control(action: &str) -> anyhow::Result<()> {
        use windows_service::{
            service::ServiceAccess,
            service_manager::{ServiceManager, ServiceManagerAccess},
        };
        let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)?;
        let service = manager.open_service(SERVICE_NAME, ServiceAccess::all())?;
        match action {
            "start" => service.start(&[] as &[OsString])?,
            "stop" => {
                service.stop()?;
            }
            _ => anyhow::bail!("unknown service action: {action}"),
        }
        Ok(())
    }
}

#[cfg(windows)]
pub use windows::*;
