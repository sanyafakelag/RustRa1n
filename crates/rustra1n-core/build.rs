fn main() {
    #[cfg(feature = "libimobiledevice")]
    {
        if let Err(err) = pkg_config::Config::new()
            .atleast_version("1.2.0")
            .probe("libimobiledevice-1.0")
        {
            println!("cargo:warning=libimobiledevice-1.0 not found via pkg-config ({err}); falling back to CLI/USB detection");
            println!("cargo:rustc-cfg=rustra1n_no_libimobiledevice_ffi");
        }
        if let Err(err) = pkg_config::Config::new()
            .atleast_version("2.0.0")
            .probe("libplist-2.0")
        {
            println!("cargo:warning=libplist-2.0 not found via pkg-config ({err}); falling back to CLI/USB detection");
            println!("cargo:rustc-cfg=rustra1n_no_libimobiledevice_ffi");
        }
    }
    println!("cargo:rustc-check-cfg=cfg(rustra1n_no_libimobiledevice_ffi)");
}
