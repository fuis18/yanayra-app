use encoding::all::WINDOWS_1252;
use encoding::{EncoderTrap, Encoding};
use std::io::Write;
use std::net::TcpStream;

// cargo add encoding

#[allow(dead_code)]
pub fn print_to_printer(text: String) -> Result<(), String> {
    let mut stream = TcpStream::connect("192.168.0.252:9100")
        .map_err(|e| format!("Error conexión impresora: {}", e))?;

    let saltos = "\r\n".repeat(10);

    let init = b"\x1B\x40";
    let charset = b"\x1B\x74\x10"; // WINDOWS-1252
    let margen = b"\x1D\x4C\x18\x00";
    let grande = b"\x1D\x21\x11";

    let encoded_text = WINDOWS_1252.encode(&text, EncoderTrap::Replace).unwrap();

    let mut data = Vec::new();
    data.extend_from_slice(init);
    data.extend_from_slice(charset);
    data.extend_from_slice(margen);
    data.extend_from_slice(grande);
    data.extend_from_slice(&encoded_text);
    data.extend_from_slice(saltos.as_bytes());

    stream.write_all(&data).map_err(|e| e.to_string())?;

    Ok(())
}
