use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliArgs {
    pub config_path: PathBuf,
    pub password: Option<String>,
    pub log_path: Option<PathBuf>,
    pub lock_path: Option<PathBuf>,
    pub headless_smoke_exit: bool,
}

pub fn parse_args<I>(args: I) -> Result<CliArgs, String>
where
    I: IntoIterator<Item = String>,
{
    let mut iter = args.into_iter();
    let _bin = iter.next();

    let mut config_path: Option<PathBuf> = None;
    let mut password: Option<String> = None;
    let mut log_path: Option<PathBuf> = None;
    let mut lock_path: Option<PathBuf> = None;
    let mut headless_smoke_exit = false;

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--config" | "-c" => {
                let val = iter.next().ok_or("Argumen --config membutuhkan path file .seb")?;
                config_path = Some(PathBuf::from(val));
            }
            "--password" | "-p" => {
                let val = iter.next().ok_or("Argumen --password membutuhkan nilai")?;
                password = Some(val);
            }
            "--log" => {
                let val = iter.next().ok_or("Argumen --log membutuhkan path file log")?;
                log_path = Some(PathBuf::from(val));
            }
            "--lock" => {
                let val = iter.next().ok_or("Argumen --lock membutuhkan path lockfile")?;
                lock_path = Some(PathBuf::from(val));
            }
            "--smoke-exit" => {
                headless_smoke_exit = true;
            }
            "--help" | "-h" => {
                return Err("Penggunaan: seb-linux --config <file.seb> [--password <pwd>] [--log <file.log>] [--lock <file.lock>] [--smoke-exit]".to_string());
            }
            other => {
                return Err(format!("Argumen tidak dikenal: {other}"));
            }
        }
    }

    let config_path = config_path.ok_or("Path konfigurasi wajib diisi (--config <file.seb>)")?;
    Ok(CliArgs {
        config_path,
        password,
        log_path,
        lock_path,
        headless_smoke_exit,
    })
}
