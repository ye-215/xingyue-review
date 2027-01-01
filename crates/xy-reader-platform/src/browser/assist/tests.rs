use super::*;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xy-browser-assist-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn install_status_uninstall_lifecycle_and_size_validation() {
    let root = temp_dir("life");
    let source = root.join("src.bin");
    std::fs::write(&source, b"mock-component").unwrap();
    std::fs::write(root.join(LOADER_NAME), b"mock-loader").unwrap();
    assert!(!component_status(&root).installed);
    let installed = install_component(&root, &source).unwrap();
    assert!(installed.is_file());
    assert!(installed.parent().unwrap().join(LOADER_NAME).is_file());
    assert!(component_status(&root).installed);
    uninstall_component(&root).unwrap();
    assert!(!component_status(&root).installed);
    let empty = root.join("empty.bin");
    std::fs::write(&empty, b"").unwrap();
    assert!(install_component(&root, &empty).is_err());
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
fn write_mock_script(root: &Path, body: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let path = root.join("mock-browser-assist");
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

#[cfg(unix)]
#[test]
fn sidecar_solver_parses_json_and_honours_cancel() {
    let root = temp_dir("solver");
    let ok = write_mock_script(
        &root,
        r#"read line; printf '%s' '{"final_url":"https://e.test/final","body":"clearance ok","cookies":[["cf_clearance","abc"]]}'"#,
    );
    let solver = SidecarBrowserSolver::new(ok);
    let resp = solver
        .solve(
            &BrowserSolveRequest {
                url: "https://e.test/challenge".into(),
                wait_ms: 100,
            },
            &SourceCancel::new(),
        )
        .unwrap();
    assert_eq!(resp.final_url, "https://e.test/final");
    assert_eq!(resp.body, "clearance ok");
    assert_eq!(resp.cookies, vec![("cf_clearance".into(), "abc".into())]);

    let slow = write_mock_script(&root, "sleep 5; echo '{}'");
    let cancel = SourceCancel::new();
    let cancel_clone = cancel.clone();
    let solver = SidecarBrowserSolver::new(slow);
    let handle = thread::spawn(move || {
        solver.solve(
            &BrowserSolveRequest {
                url: "https://e.test/slow".into(),
                wait_ms: 0,
            },
            &cancel_clone,
        )
    });
    thread::sleep(Duration::from_millis(150));
    cancel.cancel();
    assert_eq!(handle.join().unwrap().unwrap_err(), BrowserError::Cancelled);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn missing_component_and_non_http_scheme_are_rejected() {
    let root = temp_dir("missing");
    let solver = SidecarBrowserSolver::new(component_binary(&root));
    let err = solver
        .solve(
            &BrowserSolveRequest {
                url: "https://e.test".into(),
                wait_ms: 0,
            },
            &SourceCancel::new(),
        )
        .unwrap_err();
    assert!(matches!(err, BrowserError::Unsupported(_)));
    let root2 = temp_dir("scheme");
    let bin = component_binary(&root2);
    std::fs::create_dir_all(bin.parent().unwrap()).unwrap();
    std::fs::write(&bin, b"x").unwrap();
    let solver = SidecarBrowserSolver::new(bin);
    let err = solver
        .solve(
            &BrowserSolveRequest {
                url: "file:///etc/passwd".into(),
                wait_ms: 0,
            },
            &SourceCancel::new(),
        )
        .unwrap_err();
    assert!(matches!(err, BrowserError::Unsupported(_)));
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&root2);
}

#[test]
fn webview2_runtime_support_matches_windows_target() {
    assert_eq!(webview2_runtime_supported(), cfg!(windows));
}
