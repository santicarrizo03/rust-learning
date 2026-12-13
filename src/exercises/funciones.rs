// 1. ¿Qué es una función?
// Una función es un bloque de código que realiza una tarea específica y puede ejecutarse cuando la necesitamos.

// fn main() {
//     say_hello();
// }

// fn say_hello() {
//     println!("Hello from Rust!");
// }

// Resultado:
// Hello from Rust!


// Analicemos:
// - fn: declara una función.
// - say_hello: nombre de la función.
// - (): indica que no recibe parámetros.
// - {}: contiene las instrucciones.
// La función main() llama a say_hello(), por eso se ejecuta.

// Importante: declarar una función no significa ejecutarla. Para ejecutarla, debemos llamarla desde otra función.

// 2. Funciones con parámetros
// Los parámetros permiten enviar información a una función.

// Imaginemos que queremos mostrar el consumo de CPU de diferentes servidores.
// fn main() {
//     show_cpu_usage(45.5);
//     show_cpu_usage(82.0);
// }

// fn show_cpu_usage(cpu: f64) {
//     println!("CPU Usage: {}%", cpu);
// }


// Resultado:
// CPU Usage: 45.5%
// CPU Usage: 82%

// Observá esta declaración:
// fn show_cpu_usage(cpu: f64)


// Estamos indicando que la función recibe un parámetro llamado cpu, cuyo tipo es f64.

// Podemos recibir varios parámetros:
// fn show_server_status(server_name: &str, cpu: f64) {
//     println!("Server: {}", server_name);
//     println!("CPU Usage: {}%", cpu);
// }


// Y llamarla así:
// show_server_status("AWS-Web-Server", 82.5);


// Regla de Rust: los parámetros deben tener su tipo de dato declarado.

// 3. Funciones que devuelven valores
// Hasta ahora, nuestras funciones ejecutaban instrucciones, pero no devolvían resultados.

// En Rust podemos devolver información utilizando -> para indicar el tipo de retorno.

// Ejemplo:
// fn get_cpu_usage() -> f64 {
//     75.5
// }

// fn main() {
//     let cpu = get_cpu_usage();

//     println!("CPU Usage: {}%", cpu);
// }


// Analicemos:
// fn get_cpu_usage() -> f64


// Esto significa que la función devuelve un valor de tipo f64.

// Y acá aparece un concepto muy importante:
// 75.5


// No tiene ;.

// En Rust, la última expresión de una función puede convertirse automáticamente en su valor de retorno.

// También podemos escribirlo explícitamente con return:
// fn get_cpu_usage() -> f64 {
//     return 75.5;
// }


// Ambas formas funcionan.
// Diferencia entre expresión e instrucción
// Esta diferencia es fundamental en Rust.

// Con punto y coma:
// fn get_cpu_usage() -> f64 {
//     let cpu = 75.5;
//     cpu;
// }


// Este código no compila porque cpu; es una instrucción y no devuelve el valor esperado.

// Sin punto y coma:
// fn get_cpu_usage() -> f64 {
//     let cpu = 75.5;
//     cpu
// }


// Ahora sí devuelve 75.5.
// Elemento	Función
// ;	Finaliza una instrucción.
// Sin ;	La expresión puede devolver un valor.
// -> f64	Indica que la función devuelve un decimal f64.
// return	Devuelve explícitamente un valor.


// 4. Combinar parámetros y retornos
// Ahora vamos a utilizar una función para determinar el estado de un servidor.
// fn get_server_status(cpu: f64) -> &str {
//     if cpu >= 80.0 {
//         "CRITICAL"
//     } else if cpu >= 60.0 {
//         "WARNING"
//     } else {
//         "NORMAL"
//     }
// }

// fn main() {
//     let cpu_usage = 85.0;

//     let status = get_server_status(cpu_usage);

//     println!("Server Status: {}", status);
// }


// Resultado:
// Server Status: CRITICAL


// Fijate en algo interesante: la función recibe un número y devuelve un texto.

// No imprime directamente el resultado. Devuelve un valor que después podemos utilizar en otra parte del programa.

// Esto es muy habitual en el desarrollo de software.

// 5. Alcance de las variables (Scope)
// Una variable declarada dentro de una función pertenece a esa función.

// Por ejemplo:
// fn calculate_cpu() {
//     let cpu = 75.5;
//     println!("CPU: {}", cpu);
// }

// fn main() {
//     calculate_cpu();

//     // println!("{}", cpu); // Error
// }


// La variable cpu existe dentro de calculate_cpu(), pero no podemos acceder directamente desde main().

// Si necesitamos utilizar ese valor en otra función, podemos devolverlo o pasarlo como parámetro.

pub fn get_server_status(cpu: f64) -> &'static str {
    if cpu >= 80.0 {
        "CRITICAL"
    } else if cpu >= 60.0 {
        "WARNING"
    } else {
        "NORMAL"
    }
}

pub fn show_server_report (server_name: &str, cpu: f64,memory: u32) {
    let status   = get_server_status(cpu);
    println!("Server: {}", server_name);
    println!("CPU Usage: {}%", cpu);
    println!("Memory Usage: {} MB", memory);
    println!("Status: {}", status);
}