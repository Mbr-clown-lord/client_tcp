use crate::apperror::AppError;
use windows::Win32::Networking::WinSock::{
    SEND_RECV_FLAGS, SOCKADDR, SOCKADDR_IN, SOCKET, SOCKET_ERROR, send, sendto,
};

pub type Result<T> = std::result::Result<T, AppError>;

pub fn send_tcp(tcp_socket: SOCKET, msg: &str) -> Result<()> {
    let data = msg.as_bytes();
    let total_len = data.len() as u32;
    let mut offset = 0u32;

    while offset < total_len {
        let chunk_size = std::cmp::min(1012, (total_len - offset) as usize) as u32;

        let mut header = Vec::new();
        header.extend_from_slice(&total_len.to_be_bytes());
        header.extend_from_slice(&offset.to_be_bytes());
        header.extend_from_slice(&chunk_size.to_be_bytes());

        let chunk_data = &data[offset as usize..(offset + chunk_size) as usize];
        unsafe {
            let ret1 = send(tcp_socket, &header, SEND_RECV_FLAGS(0));
            if ret1 == SOCKET_ERROR {
                return Err(AppError::Io(std::io::Error::last_os_error().into()));
            }
            let ret2 = send(tcp_socket, &chunk_data, SEND_RECV_FLAGS(0));
            if ret2 == SOCKET_ERROR {
                return Err(AppError::Io(std::io::Error::last_os_error().into()));
            }
        }
        offset += chunk_size;
    }
    Ok(())
}

pub fn send_udp(
    udp_socket: SOCKET,
    socket_addr: SOCKADDR_IN,
    addr_len: i32,
    msg: &str,
) -> Result<()> {
    let data = msg.as_bytes();
    let total_len = data.len() as u32;
    let mut offset = 0u32;

    while offset < total_len {
        let chunk_size = std::cmp::min(1012, (total_len - offset) as usize) as u32;

        let mut header = Vec::new();
        header.extend_from_slice(&total_len.to_be_bytes());
        header.extend_from_slice(&offset.to_be_bytes());
        header.extend_from_slice(&chunk_size.to_be_bytes());

        let chunk_data = &data[offset as usize..(offset + chunk_size) as usize];
        unsafe {
            let ret1 = sendto(
                udp_socket,
                &header,
                0,
                &socket_addr as *const SOCKADDR_IN as *const SOCKADDR,
                addr_len,
            );

            if ret1 == SOCKET_ERROR {
                return Err(AppError::Io(std::io::Error::last_os_error().into()));
            }

            let ret2 = sendto(
                udp_socket,
                &chunk_data,
                0,
                &socket_addr as *const SOCKADDR_IN as *const SOCKADDR,
                addr_len,
            );

            if ret2 == SOCKET_ERROR {
                return Err(AppError::Io(std::io::Error::last_os_error().into()));
            }
            // let ret1 = send(tcp_socket, &header, SEND_RECV_FLAGS(0));
            // if ret1 == SOCKET_ERROR {
            //     return Err(AppError::Io(std::io::Error::last_os_error().into()));
            // }
            // let ret2 = send(tcp_socket, &chunk_data, SEND_RECV_FLAGS(0));
            // if ret2 == SOCKET_ERROR {
            //     return Err(AppError::Io(std::io::Error::last_os_error().into()));
            // }
        }
        offset += chunk_size;
    }
    Ok(())

    // unsafe {
    //     let ret = sendto(
    //         udp_socket,
    //         msg.as_bytes(),
    //         0,
    //         &socket_addr as *const SOCKADDR_IN as *const SOCKADDR,
    //         addr_len,
    //     );

    //     if ret == SOCKET_ERROR {
    //         return Err(AppError::Io(std::io::Error::last_os_error().into()));
    //     }
    // }
    // Ok(())
}
