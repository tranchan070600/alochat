//! Explicit offline copy; does not replace or delete the original profile.
#[cfg(feature = "sqlcipher")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err("Usage: encrypt_profile_copy SOURCE.db NEW_DESTINATION.db".into());
    }
    if !std::path::Path::new(&args[0]).is_file() {
        return Err("Source database does not exist".into());
    }
    zalo_store::ZaloDb::export_sqlcipher_file_copy(&args[0], &args[1])?;
    println!("Encrypted copy verified. Original preserved. Keep the new .db and .db.key together.");
    Ok(())
}
#[cfg(not(feature = "sqlcipher"))]
fn main() {
    eprintln!("Build this tool with --features sqlcipher");
    std::process::exit(2);
}
