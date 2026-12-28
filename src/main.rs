fn main() {
    #[cfg(feature = "gui")]
    {
        if let Some(res) = forja_gui_rt::ejecutar_payload_embebido_stream(|l| println!("{l}")) {
            match res {
                Ok(()) => return,
                Err(e) => {
                    eprintln!("❌ Error en la app GUI: {e}");
                    std::process::exit(1);
                }
            }
        }
    }
    // Intentar ejecutar el bytecode incrustado (VM común).
    if forja::selfrun::try_selfrun().is_some() {
        return;
    }

    eprintln!("Forja Runtime: Este ejecutable es un stub de ejecución y no puede ejecutarse directamente sin bytecode incrustado.");
    std::process::exit(1);
}
