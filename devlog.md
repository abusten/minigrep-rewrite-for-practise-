# v1：基本功能实现
开发内容：
- 实现最基础的功能
新建项目：`cargo new minigrep`

实现的这个项目使用时最基本的功能是查找，因此需要查找的字符串内容与文件，因此使用时的运行命令是：
`cargo run -- searching_string filemane.txt`
## 设计读取命令内容模块
main.rs：
```rust
// in main.rs
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();//不直接使用use std::env::args的原因：args会使用多次
    dbg!(args);
}
```
其中collect()通过迭代器访问输入的动态数组内容
## 设计存储读取的参数模块
```rust
    let query = &args[1];
    let file_path = &args[2];

    println!("Searching for {}", query);
    println!("In file {}", file_path);
```
为增加可读性使用`query`和·`file_path`
## 设计文件读取模块
```rust
    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    println!("With text:\n{contents}");
```
## 目前项目内容：
main.rs:
```rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let query = &args[1];
    let file_path = &args[2];

    println!("Searching for {}", query);
    println!("In file {}", file_path);
//    dbg!(args);

    let contents = std::fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    println!("With text:\n{contents}");
}
```
使用效果：
```
PS D:\vscode\rust\minigrep> cargo run -- the poem.txt
   Compiling minigrep v0.1.0 (D:\vscode\rust\minigrep)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.20s
     Running `target\debug\minigrep.exe the poem.txt`
Searching for the
In file poem.txt
With text:
I'm nobody! Who are you?
Are you nobody, too?
Then there's a pair of us - don't tell!
They'd banish us, you know.
How dreary to be somebody!
How public, like a frog
To tell your name the livelong day
To an admiring bog!
```
# v2:模块化和错误处理
实现内容：
- 整合杂乱的配置变量
- 拆分main函数里的多个不同功能
- 细化错误提示
## 分离main函数
关于处理庞大的main()函数，rust社区给出了统一的指导方案：
1. 将程序分割为 main.rs 和 lib.rs，并将程序的逻辑代码移动到后者内
2. 命令行解析属于非常基础的功能，严格来说不算是逻辑代码的一部分，因此还可以放在 main.rs 中
也就是将main.rs作为程序的启动器，lib.rs实现程序的具体内部逻辑
按照这个方案，将重新梳理后，可以得出 main 函数应该包含的功能:
- 解析命令行参数
- 初始化其它配置
- 调用 lib.rs 中的 run 函数，以启动逻辑代码的运行
- 如果 run 返回一个错误，需要对该错误进行处理
这个方案叫：关注点分离(Separation of Concerns)。简而言之，main.rs 负责启动程序，lib.rs 负责逻辑代码的运行。从测试的角度而言，这种分离也非常合理： lib.rs 中的主体逻辑代码可以得到简单且充分的测试。
## 分离命令行解析
分离成单独的函数并放在main.rs里：
```rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let (query,file_path) = parse_config(&args)

    println!("Searching for {}", query);
    println!("In file {}", file_path);
//    dbg!(args);

    let contents = std::fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    println!("With text:\n{contents}");
}

fn parse_config(args : &[String]) -> (&str:String,&str:String){
    let query = &args[1];
    let file_path = &args[2];

    (query,file_path)
}
```
## 聚合配置变量
使用一个统一的结构体存放配置变量
```rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = parse_config(&args);

    println!("Searching for {}", config.query);
    println!("In file {}", config.file_path);
//    dbg!(args);

    let contents = std::fs::read_to_string(config.file_path)
        .expect("Should have been able to read the file");

    println!("With text:\n{contents}");
}

struct Config {
    query:String,
    file_path:String,
}

fn parse_config(args : &[String]) -> Config {
    let query = args[1].clone();
    let file_path = args[2].clone();

    Config{query,file_path}
}
```
Config里的query和file_path存储的是String类型而不是引用类型，因此没有用&args而是args，所以拥有内部字符串的所有权。
使用clone()也可以作证这一点。
但是使用clone()虽然不会有所有权、借用问题，但是会有性能损耗，以下是良医中不用clone()而是使用env::args()迭代器里那String的方式：
```rust
use std::env;

struct Config {
    query: String,
    file_path: String,
}

fn parse_config(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
    args.next(); // 跳过程序名
    let query = args.next().ok_or("missing query")?;
    let file_path = args.next().ok_or("missing file path")?;
    Ok(Config { query, file_path })
}

fn main() {
    let config = parse_config(env::args()).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });

    println!("Searching for {}", config.query);
    println!("In file {}", config.file_path);

    let contents = std::fs::read_to_string(&config.file_path).expect("read file failed");
    println!("With text:\n{contents}");
}
```
之后还可以通过OOP优化
```rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::new(&args);

    println!("Searching for {}", config.query);
    println!("In file {}", config.file_path);
//    dbg!(args);

    let contents = std::fs::read_to_string(config.file_path)
        .expect("Should have been able to read the file");

    println!("With text:\n{contents}");
}

struct Config {
    query:String,
    file_path:String,
}

impl Config{
    fn new(args : &[String]) -> Config {
    let query = args[1].clone();
    let file_path = args[2].clone();

    Config{query,file_path}
    }
}
```
## 错误处理

不输入任何命令参数给出的报错是
```
$ cargo run
   Compiling minigrep v0.1.0 (file:///projects/minigrep)
    Finished dev [unoptimized + debuginfo] target(s) in 0.0s
     Running `target/debug/minigrep`
thread 'main' panicked at 'index out of bounds: the len is 1 but the index is 1', src/main.rs:27:21
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
### 改进报错信息
使用panic!函数的被动触发功能的报错信息不可控，因此使用主动调用的方式
```rust
impl Config{
    fn new(args : &[String]) -> Config {
    if args.len()<3 {
        panic!("not enough arguments");
    }
    let query = args[1].clone();
    let file_path = args[2].clone();

    Config{query,file_path}
    }
}
```
现在参数输入错误时会显示更具体的信息：
```
PS D:\vscode\rust\minigrep> cargo run
   Compiling minigrep v0.1.0 (D:\vscode\rust\minigrep)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.95s
     Running `target\debug\minigrep.exe`

thread 'main' (30828) panicked at src\main.rs:26:9:
not enough arguments
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
error: process didn't exit successfully: `target\debug\minigrep.exe` (exit code: 101)
```
但是还是有一大堆debug输出，对用户不友好，因此需要改进，panic!是不合适的，他更适合对开发者而言的错误，而不是对用户而言的错误。
#### panic深入剖析
假设一个直接从文件读取数据的操作失败了，有没有好的方法通知处理者为什么失败？如果成功有如何把读取结果返回调用者？
#####  不可恢复的错误
假设文件读取操作发生在系统启动阶段，那么一旦文件读取失败，那么系统启动也将失败，这意味着该失败是不可恢复的错误，无论是因为文件不存在还是操作系统硬盘的问题，这些只是错误的原因不同，但是归根到底都是不可恢复的错误。

对于不可恢复的错误，panic!是很好的解决方案。在 Rust 中触发 panic 有两种方式：被动触发和主动调用。
##### 被动触发
##### 主动调用
##### backtrace栈展开
##### panic!的两种终止方式
当出现 panic! 时，程序提供了两种方式来处理终止流程：栈展开和直接终止。

其中，默认的方式就是 栈展开，这意味着 Rust 会回溯栈上数据和函数调用，因此也意味着更多的善后工作，好处是可以给出充分的报错信息和栈调用信息，便于事后的问题复盘。直接终止，顾名思义，不清理数据就直接退出程序，善后工作交与操作系统来负责。


### 使用Result改进错误处理代替panic
这下只能使用Result了，就是返回一个Result：成功时包含Config实例；失败时包含一条错误信息。
注：从代码惯例的角度出发，new 往往不会失败，毕竟新建一个实例没道理失败，对不？因此修改为 build 会更加合适。
```rust
impl Config{
    fn build(args : &[String]) -> Result<Config, &'static str> {
    if args.len()<3 {
        panic!("not enough arguments");
    }
    let query = args[1].clone();
    let file_path = args[2].clone();

    Ok(Config{query,file_path})
    }
}
```
#### 可恢复的错误Result
当遇到不需要导致系统崩溃的错误时，panic!就不合适了（如我们有一台消息服务器，每个用户都通过 websocket 连接到该服务器来接收和发送消息，该过程就涉及到 socket 文件的读写，那么此时，如果一个用户的读写发生了错误，显然不能直接 panic，否则服务器会直接崩溃，所有用户都会断开连接），这时候应该使用Result枚举类型来处理错误。
Result枚举类型定义如下：
```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```
泛型参数 T 代表成功时存入的正确值的类型，存放方式是 Ok(T)，E 代表错误时存入的错误值，存放方式是 Err(E)，枯燥的讲解永远不及代码生动准确，因此先来看下打开文件的例子：
```rust
use std::fs;

fn main() {
    let contents = fs::read_to_string("hello.txt").expect("read file failed");
    println!("With text:\n{contents}");
}
```
### 处理返回的Result
下面是目前更改的整体代码：
```rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err|{
        println!("Problem parsing arguments: {err}");
        std::process::exit(1);
    });

    println!("Searching for {}", config.query);
    println!("In file {}", config.file_path);
//    dbg!(args);

    let contents = std::fs::read_to_string(config.file_path)
        .expect("Should have been able to read the file");

    println!("With text:\n{contents}");
}

struct Config {
    query:String,
    file_path:String,
}

impl Config{
    fn build(args : &[String]) -> Result<Config, &'static str> {
    if args.len()<3 {
        panic!("not enough arguments");
    }
    let query = args[1].clone();
    let file_path = args[2].clone();

    Ok(Config{query,file_path})
    }
}
```
上面代码有几点值得注意:

当 Result 包含错误时，我们不再调用 panic 让程序崩溃，而是通过 process::exit(1) 来终结进程，其中 1 是一个信号值(事实上非 0 值都可以)，通知调用我们程序的进程，程序是因为错误而退出的。
unwrap_or_else 是定义在 Result<T,E> 上的常用方法，如果 Result 是 Ok，那该方法就类似 unwrap：返回 Ok 内部的值；如果是 Err，就调用闭包中的自定义代码对错误进行进一步处理
综上可知，config 变量的值是一个 Config 实例，而 unwrap_or_else 闭包中的 err 参数，它的类型是 'static str，值是 “not enough arguments” 那个字符串字面量。

运行后，可以看到以下输出：
```
$ cargo run
   Compiling minigrep v0.1.0 (D:\vscode\rust\minigrep)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.82s
     Running `target\debug\minigrep.exe`
Problem parsing arguments: not enough arguments
error: process didn't exit successfully: `target\debug\minigrep.exe` (exit code: 1)
```
终于，我们得到了自己想要的输出：既告知了用户为何报错，又消除了多余的 debug 信息，非常棒。
### 分离主体逻辑

# v3:测试驱动开发
测试驱动开发模式(TDD, Test Driven Development)：

编写一个注定失败的测试，并且失败的原因和你指定的一样
编写一个成功的测试
编写你的逻辑代码，直到通过测试
这三个步骤将在开发过程中不断循环，直到所有的代码都开发完成并成功通过所有测试。

## 注定失败的测试
