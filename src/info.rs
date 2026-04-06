pub fn usage() {
    println!("Basic utility for browsing in local files");
    println!("pisa <OPTION>");
    println!("OPTIONS:");
    println!("search [query] - not implemented");
    println!("index [dir_path] - indexes given dir");
    println!("serve <index-file> [address] - serves given TCP connection");
    println!("help - displays this message");
}
