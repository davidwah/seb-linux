mod cli;
mod session;
mod shutdown;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args = match cli::parse_args(std::env::args()) {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(2);
        }
    };

    match session::run_session(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("SEB Linux gagal: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use seb_config::ExamSettings;

    #[test]
    fn cli_requires_config_flag() {
        let res = cli::parse_args(vec!["seb-linux".into()]);
        assert!(res.is_err());

        let ok = cli::parse_args(vec![
            "seb-linux".into(),
            "--config".into(),
            "exam.seb".into(),
            "--smoke-exit".into(),
        ])
        .unwrap();
        assert_eq!(ok.config_path.to_string_lossy(), "exam.seb");
        assert!(ok.headless_smoke_exit);
    }

    #[test]
    fn cli_accepts_positional_file_and_file_uri() {
        let ok = cli::parse_args(vec![
            "seb-linux".into(),
            "file:///home/siswa/Downloads/UJIAN%20SKOMDA%20(1).seb".into(),
        ])
        .unwrap();
        assert_eq!(
            ok.config_path.to_string_lossy(),
            "/home/siswa/Downloads/UJIAN SKOMDA (1).seb"
        );
    }

    #[test]
    fn instance_lock_prevents_second_instance_and_cleans_up() {
        let lock_path = std::env::temp_dir().join(format!("seb_lock_unit_{}.lock", std::process::id()));
        let _ = std::fs::remove_file(&lock_path);

        {
            let _first = shutdown::InstanceLock::acquire(&lock_path).expect("lock pertama harus berhasil");
            assert!(lock_path.exists());
            assert!(shutdown::InstanceLock::acquire(&lock_path).is_err());
        }
        assert!(!lock_path.exists());
    }

    #[test]
    fn respects_allow_quit_and_quit_password() {
        let mut s = ExamSettings::default();
        s.allow_quit = false;
        assert!(!session::can_exit_session(&s, None));

        s.allow_quit = true;
        assert!(session::can_exit_session(&s, None));
    }
}
