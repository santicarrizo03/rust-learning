// 1. Condicionales: if, else if y else
// Los condicionales permiten ejecutar diferentes instrucciones dependiendo de si una condición es verdadera o falsa.

// Por ejemplo, imaginemos que tenemos un servidor EC2 y queremos evaluar su utilización de CPU.

pub fn condicionalifelse() {
  let cpu_usage: f64 = 82.5;

  if(cpu_usage > 80.0) {
    println!("Warning: CPU usage is high at {}%", cpu_usage);
  } else {
    println!("CPU usage is normal at {}%", cpu_usage);
  }
}

// En este ejemplo:
// - if: evalúa una condición.
// - cpu_usage > 80.0: condición que debe cumplirse.
// - else: se ejecuta cuando la condición anterior es falsa.

pub fn ifelseif () {
  let cpu_usage: f64 = 65.0;

  if(cpu_usage >= 80.0) {
    println! ("Critical: high CPU usage");
  } else if(cpu_usage >= 60.0) {
    println!("Warning: CPU usage is elevated")
  } else {
    println!("CPU usage is normal");
  }
}

// CPU	Resultado
// 90%	Critical
// 75%	Warning
// 40%	Normal
// Importante: Rust evalúa las condiciones de arriba hacia abajo. Cuando encuentra una verdadera, ejecuta ese bloque y omite los siguientes.

// 2. El bucle loop
// loop permite repetir instrucciones indefinidamente hasta que indiquemos que debe detenerse.


pub fn loopcond () {
  let mut attempts = 0;

  loop {
    attempts += 1;

    println!("Checking server...");

    if attempts == 3 {
      println!("Maximum attempts reached");
      break
    }
  }
}

// 3. El bucle while
// while repite instrucciones mientras una condición sea verdadera.

pub fn condicionalwhile () {
  let mut cpu_usage = 50;

  while cpu_usage < 90 {
    println!("CPU usage: {}%", cpu_usage);
    
    cpu_usage += 10;

  }
  println!("Monitoring stopped.")
}

// Diferencia principal:
// - loop: continúa hasta que usamos break u otra salida explícita.
// - while: continúa mientras la condición sea verdadera.

// 4. El bucle for
// for permite recorrer rangos y colecciones de datos.
// Por ejemplo, recorrer los números del 1 al 5:

pub fn forloop (){
  for num in 1..=5 {
    println!("Monitoring check: {}", num);
  }
}


// Hay una diferencia importante entre estos rangos:
// Expresión	Resultado
// 1..5	1, 2, 3, 4
// 1..=5	1, 2, 3, 4, 5


// 5. Resumen de los cuatro mecanismos
// Mecanismo	¿Para qué sirve?
// if / else	Tomar decisiones.
// loop	Repetir indefinidamente hasta salir.
// while	Repetir mientras una condición sea verdadera.
// for	Recorrer rangos o colecciones.