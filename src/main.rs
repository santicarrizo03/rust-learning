fn main() {
    println!("Hello, world!");
    datatypes();
}

fn datatypes () {
    let server_name: &str = "AWS-Web-Server";
    let instance_id: &str = "i-1234567890";
    let mut  cpu_usage: f64 = 35.5;
    let memory_usage: u32 = 4096;
    let server_status: bool = true;

    println!("Server Name: {}", server_name);
    println!("Instance ID: {}", instance_id);
    println!("CPU Usage: {}%", cpu_usage);
    println!("Memory Usage: {} MB", memory_usage);
    println!("Server Status: {}", server_status);

    cpu_usage = 82.5;
    println!("Updated CPU Usage: {}%", cpu_usage);
}