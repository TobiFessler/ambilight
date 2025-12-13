//! Serial port discovery logic

use crate::error::SerialError;

/// Find a serial port matching one of the patterns
pub fn find_port(patterns: &[String]) -> Result<String, SerialError> {
    let ports = list_ports()?;

    tracing::debug!("Available serial ports: {:?}", ports);

    for pattern in patterns {
        if let Some(port) = ports
            .iter()
            .find(|p| p.to_lowercase().contains(&pattern.to_lowercase()))
        {
            tracing::info!("Found matching port: {} (pattern: {})", port, pattern);
            return Ok(port.clone());
        }
    }

    Err(SerialError::PortNotFound {
        patterns: patterns.to_vec(),
        available: ports,
    })
}

/// List all available serial ports
pub fn list_ports() -> Result<Vec<String>, SerialError> {
    let ports = tokio_serial::available_ports()
        .map_err(|e| SerialError::EnumerationFailed(e.to_string()))?;

    let mut names: Vec<String> = ports.iter().map(|p| p.port_name.clone()).collect();

    names.sort();
    Ok(names)
}
