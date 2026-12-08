pub fn monitoring_cpu() {
  let mut cpu_usage: f64 = 35.0;

  println!("Initial CPU usage: {}%", cpu_usage);

  if(cpu_usage >= 80.0) {
    println!("Server Status: CRITICAL");
  } else if(cpu_usage >= 60.0) {
    println!("Server Status: WARNING");
  } else {
    println!("Server Status: NORMAL");
  }

  println!("Increasing CPU usage...");

  while cpu_usage < 90.0 {
    cpu_usage += 10.0;
    println!("CPU usage: {}%", cpu_usage);
  }
  println!("Monitoring completed.");
}