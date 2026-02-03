fn main() {
    println!("Hello, world!");

    let listener = std::net::TcpListener::bind("127.0.0.1:8080").unwrap();

    println!(
        "Server listening on port http://{}",
        listener.local_addr().unwrap()
    );
    for stream in listener.incoming() {
        let stream = stream.unwrap();
        println!("Connection from: {}", stream.peer_addr().unwrap());
    }
}
