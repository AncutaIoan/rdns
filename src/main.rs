struct Route {
    ip: String,
    domain: String,
}

impl Route {
    fn show_test(&self) {
        println!("Domain: {}, IP: {}", self.domain, self.ip);
    }
}
struct Header {
    id: u16,
    qr: bool,
    op_code: u8,
    aa: bool,
    tc: bool,
    rd: bool,
    ra: bool,
    z: u8,
    r_code: u8,
    qd_count: u16,
    ad_count: u16,
    an_count: u16,
    ar_count: u16,
}

struct Question {
    name: String,
    qtype: String,
    class: String,
}

struct Answer {
    name: String,
    record_type: String,
    class: String,
    ttl: u16,
    rd_length: u16,
    r_data: String,
}

struct Authority {
    name: String,
    auth_type: String,
    class: String,
    ttl: u16,
    rd_length: u16,
    r_data: String,
}

struct Additional {
    name: String,
    add_type: String,
    class: String,
    rd_length: u16,
    r_data: u16,
}

struct DnsPacket {
    header: Header,
    question: Question,
    answer: Answer,
    authority: Authority,
    additional: Additional,
}

fn main() {
    let route = Route {
        ip: "1.2.2.3".to_string(),
        domain: "google.com".to_string(),
    };

    println!("Hello, world!");
    println!("Something");

    route.show_test();
}
