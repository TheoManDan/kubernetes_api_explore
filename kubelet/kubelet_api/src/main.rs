use std::io::{stdout, Write};
use std::path::Path;
use curl::easy::Easy;


fn http_get_ssl(_url: &str, _ca: &Path, _sslcert: &Path, _sslkey: &Path) -> String {
    // general curl / ssl configuration
    let mut easy = Easy::new();
    let _ = easy.cainfo(_ca);
    let _ = easy.ssl_cert(_sslcert);
    let _ = easy.ssl_key(_sslkey);

    // set the url
    easy.url(_url).unwrap();
   
    // add the response to a Vec
    let mut _response_bytes = Vec::new();
    let mut transfer = easy.transfer();

    transfer.write_function(|data| {
        _response_bytes.extend_from_slice(data);
        Ok(data.len())
    }).unwrap();
    transfer.perform().unwrap();

    // free the resource
    drop(transfer);

    // response_bytes is only .. bytes
    let _response_text = String::from_utf8_lossy(&_response_bytes).lines().collect();
    
    return _response_text;
}

fn main() {

    // my kubelet url String
    let kubelet_url = String::from("https://127.0.0.1:10250/pods");

    // --cacert / CURLOPT_CAINFO
    let curlopt_cainfo = Path::new("tls_cert/server-ca.crt");

    // --cert   / CURLOPT_SSLCERT
    let curlopt_sslcert = Path::new("tls_cert/client-kube-apiserver.crt");

    // --key    / CURLOPT_SSLKEY
    let curlopt_sslkey = Path::new("tls_cert/client-kube-apiserver.key");

   

    let _get_response: String = http_get_ssl(&kubelet_url, &curlopt_cainfo, &curlopt_sslcert, &curlopt_sslkey);
    println!("Response {}", _get_response);
    
}