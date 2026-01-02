use futures::io::BufReader;
use futures::AsyncBufRead;
use futures::AsyncReadExt;
use futures::io::Cursor;

// This function belongs to a different crate to talk to k8s API
pub async fn get_logs() -> anyhow::Result<impl AsyncBufRead> {
    Ok(BufReader::new("Hello, world!".as_bytes()))
}

// The trait to get logs from a backend that has a k8s cluster
trait K8sLoger {
    type T: AsyncBufRead;
    
    async fn get_log_buffer() -> anyhow::Result<Self::T>;
}

// Backend 1 - Supports k8s
struct Backend1 {}

impl K8sLoger for Backend1 {
    type T = Cursor<Box<[u8]>>;
    
    async fn get_log_buffer() -> anyhow::Result<Cursor<Box<[u8]>>> {
        let mut logs = Vec::new();
        get_logs().await?.read_to_end(&mut logs).await;
        Ok(Cursor::new(logs.into()))
    }
}

// Backend 2 - Does not support K8s
struct Backend2 {}

impl K8sLoger for Backend2 {
    type T = Cursor<Box<[u8]>>;
    
    async fn get_log_buffer() -> anyhow::Result<Cursor<Box<[u8]>>> {
        Err(anyhow::Error::msg("This backend does not support K8s operations"))
    }
}

// Function to get the logs from any backend
pub async fn get_system_logs(backend_type: &str) -> anyhow::Result<Cursor<Box<[u8]>>> {
    match backend_type {
        "backend1" => {
            Backend1::get_log_buffer().await
        },
        "backend2" => {
            Backend2::get_log_buffer().await
        },
        &_ => panic!("Not supported")
    }
}

pub fn main() {
    let backend_type: &str = "backend1"; 
    get_system_logs(backend_type);
}
