mod exercises;

// fn calculate_cpu (){
//     let cpu = 75.5;
//     println!("CPU Usage: {}%", cpu);
// }

fn main() {
    //println!("Hello, world!");
    //exercises::datatypes::run();
    //exercises::saludar::say_hello("Alice");
    //exercises::condicional::condicionalifelse();
    //exercises::condicional::ifelseif();
    //exercises::condicional::loopcond();
    //exercises::condicional::condicionalwhile();
    //exercises::condicional::forloop();
    //exercises::monitoringCPU::monitoring_cpu();
    //calculate_cpu();
    exercises::funciones::show_server_report("AWS-Web-Server", 35.5, 4096);
    exercises::funciones::show_server_report("AWS-Database", 72.0, 8192);
    exercises::funciones::show_server_report("AWS-Application", 91.5, 16384);
}
