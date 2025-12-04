use std::{env, fs::File, io::BufReader};

pub fn get_addr() -> String {
  env::var("TLS_ADDR").unwrap()
}

pub fn get_config() -> Result<rustls::ServerConfig, rustls::Error> {
  let mut certs_file =
    BufReader::new(File::open(env::var("TLS_CERTS_FILE").unwrap()).unwrap());

  let mut key_file =
    BufReader::new(File::open(env::var("TLS_KEY_FILE").unwrap()).unwrap());

  let tls_certs = rustls_pemfile::certs(&mut certs_file)
    .collect::<Result<Vec<_>, _>>()
    .unwrap();

  let tls_key = rustls_pemfile::pkcs8_private_keys(&mut key_file)
    .next()
    .unwrap()
    .unwrap();

  rustls::ServerConfig::builder()
    .with_no_client_auth()
    .with_single_cert(
      tls_certs,
      rustls::pki_types::PrivateKeyDer::Pkcs8(tls_key),
    )
}
