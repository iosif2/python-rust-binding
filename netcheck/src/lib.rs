use pyo3::prelude::*;
use std::net::TcpStream;

#[pyfunction]
fn check_tcp_connection(host: &str, port: u16) -> PyResult<bool> {
    let addr = format!("{}:{}", host, port);
    match TcpStream::connect(addr) {
        Ok(_) => Ok(true),
        Err(_) => Ok(false),
    }
}

/// A Python module implemented in Rust.
#[pymodule]
fn netcheck(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(check_tcp_connection, m)?)?;
    Ok(())
}
