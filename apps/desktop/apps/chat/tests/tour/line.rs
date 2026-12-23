//! A line to the workspace that can be cut, as where a train enters a tunnel.

use std::{
    io::{Read, Write},
    net::{Shutdown, TcpListener, TcpStream},
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
};

pub struct Line {
    pub address: String,
    cut: Arc<AtomicBool>,
    held: Arc<Mutex<Vec<TcpStream>>>,
}

impl Line {
    /// Listens beside the workspace, on a port that is written as long as its own: what is sent names the address,
    /// and must not become longer when that is put right.
    pub fn to(workspace: &str) -> Self {
        let there = workspace.trim_start_matches("http://").to_owned();
        let (host, port) = there.rsplit_once(':').expect("the workspace has a port");
        let port: u16 = port.trim_end_matches('/').parse().unwrap();
        let listener = (port + 4..port + 10).find_map(|port| TcpListener::bind((host, port)).ok());
        let listener = listener.expect("a port beside the workspace is free");
        let here = listener.local_addr().unwrap().to_string();
        let there = there.trim_end_matches('/').to_owned();
        assert_eq!(here.len(), there.len());
        let (cut, held) = (
            Arc::new(AtomicBool::new(false)),
            Arc::<Mutex<Vec<_>>>::default(),
        );
        let address = format!("http://{here}");
        std::thread::spawn({
            let (cut, held) = (cut.clone(), held.clone());
            move || {
                for near in listener.incoming().flatten() {
                    let far = (!cut.load(Ordering::SeqCst)).then(|| TcpStream::connect(&there));
                    let Some(Ok(far)) = far else {
                        let _ = near.shutdown(Shutdown::Both);
                        continue;
                    };
                    let ends = [&near, &far].map(|end| end.try_clone().unwrap());
                    let mut held = held.lock().unwrap_or_else(PoisonError::into_inner);
                    held.extend(ends);
                    let names = (here.clone().into_bytes(), there.clone().into_bytes());
                    let back = (far.try_clone().unwrap(), near.try_clone().unwrap());
                    std::thread::spawn(move || carry(near, far, Some(names)));
                    std::thread::spawn(move || carry(back.0, back.1, None));
                }
            }
        });
        Self { address, cut, held }
    }

    pub fn cut(&self) {
        self.cut.store(true, Ordering::SeqCst);
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        for end in held.drain(..) {
            let _ = end.shutdown(Shutdown::Both);
        }
    }
    pub fn mend(&self) {
        self.cut.store(false, Ordering::SeqCst);
    }
}

/// Carries what comes from one end to the other, with the address of the line replaced by that of the workspace.
fn carry(mut from: TcpStream, mut to: TcpStream, names: Option<(Vec<u8>, Vec<u8>)>) {
    let mut part = vec![0; 64 * 1024];
    while let Ok(length @ 1..) = from.read(&mut part) {
        let part = &mut part[..length];
        if let Some((here, there)) = &names {
            for at in 0..length.saturating_sub(here.len() - 1) {
                if part[at..].starts_with(here) {
                    part[at..at + here.len()].copy_from_slice(there);
                }
            }
        }
        if to.write_all(part).is_err() {
            break;
        }
    }
    let _ = to.shutdown(Shutdown::Both);
}
