use client::apperror::AppError;
use client::receive::receive_tcp;
use client::send::send_tcp;
use client::winsock::{cleanup_winsock, create_stcp, init_winsock};
use std::io;
use windows::Win32::Networking::WinSock::{
    AF_INET, IN_ADDR, IN_ADDR_0, SOCKADDR, SOCKADDR_IN, SOCKET, SOCKET_ERROR, closesocket, connect,
    inet_addr,
};
use windows::core::PCSTR;

pub type Result<T> = std::result::Result<T, AppError>;

fn main() {
    run_client();
}

fn run_client() {
    if let Ok(_wsa_data) = init_winsock() {
        if let Ok(client_socket) = create_stcp() {
            let port: u16 = 9999;
            let ip_server = PCSTR(b"127.0.0.1\0".as_ptr());

            let server_addr = SOCKADDR_IN {
                sin_family: AF_INET,
                sin_port: port.to_be(),
                sin_addr: IN_ADDR {
                    S_un: IN_ADDR_0 {
                        S_addr: unsafe { inet_addr(ip_server) },
                    },
                },
                sin_zero: [0; 8],
            };

            if let Err(e) = connect_server(client_socket, server_addr) {
                eprintln!("Connect to sever failed: {}", e);
                return;
            }

            println!("[Client] Connected to sever");

            loop {
                let mut input = String::new();
                io::stdin()
                    .read_line(&mut input)
                    .expect("Failed to read line");

                let msg = input.trim();

                if msg == "exit" {
                    eprintln!("Client disconnected.");
                    break;
                }

                if let Err(e) = send_tcp(client_socket, msg) {
                    eprintln!("Send from client failed with code: {}", e);
                    break;
                }

                match receive_tcp(client_socket) {
                    Ok(msg) => {
                        let msg = std::str::from_utf8(&msg).expect("Parse to UTF-8 failed");
                        println!("Server echo: {}", msg);
                    }
                    Err(e) => {
                        eprintln!("Receive from client failed with code: {}", e);
                        break;
                    }
                }
            }

            unsafe {
                closesocket(client_socket);
            }

            if let Err(e) = cleanup_winsock() {
                eprintln!("Cleanup winsock from client failed with code: {}", e);
            }

            println!("[Client] Client is shutting down.");
        }
    }
}

fn connect_server(client_socket: SOCKET, server_addr: SOCKADDR_IN) -> Result<()> {
    unsafe {
        let ret = connect(
            client_socket,
            &server_addr as *const SOCKADDR_IN as *const SOCKADDR,
            std::mem::size_of::<SOCKADDR_IN>() as i32,
        );
        if ret == SOCKET_ERROR {
            return Err(AppError::Io(std::io::Error::last_os_error()));
        }
    };
    Ok(())
}
