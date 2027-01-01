[English](README.md) | 简体中文

# Typeshare

| Crate                | Status                                                                                                                                                                                                                                                                                                                                                                                                                                      |
|----------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| typeshare            | [![crates.io version](https://img.shields.io/crates/v/typeshare.svg)](https://crates.io/crates/typeshare) [![crate documentation](https://docs.rs/typeshare/badge.svg)](https://docs.rs/typeshare) ![MSRV](https://img.shields.io/badge/rustc-stable-blue.svg) [![crates.io downloads](https://img.shields.io/crates/d/typeshare.svg)](https://crates.io/crates/typeshare)                                                                   |
| typeshare-core       | [![crates.io version](https://img.shields.io/crates/v/typeshare-core.svg)](https://crates.io/crates/typeshare-core) [![crate documentation](https://docs.rs/typeshare-core/badge.svg)](https://docs.rs/typeshare-core) ![MSRV](https://img.shields.io/badge/rustc-stable-blue.svg) [![crates.io downloads](https://img.shields.io/crates/d/typeshare-core.svg)](https://crates.io/crates/typeshare-core)                                     |
| typeshare-annotation | [![crates.io version](https://img.shields.io/crates/v/typeshare-annotation.svg)](https://crates.io/crates/typeshare-annotation) [![crate documentation](https://docs.rs/typeshare-annotation/badge.svg)](https://docs.rs/typeshare-annotation) ![MSRV](https://img.shields.io/badge/rustc-stable-blue.svg) [![crates.io downloads](https://img.shields.io/crates/d/typeshare-annotation.svg)](https://crates.io/crates/typeshare-annotation) |
| typeshare-cli        | [![crates.io version](https://img.shields.io/crates/v/typeshare-cli.svg)](https://crates.io/crates/typeshare-cli) ![MSRV](https://img.shields.io/badge/rustc-stable-blue.svg) [![crates.io downloads](https://img.shields.io/crates/d/typeshare-cli.svg)](https://crates.io/crates/typeshare-cli)                                                                                                                                            |

_一件统御所有类型的工具，_

_一件为它们牵线 FFI 的工具，_

_一件解析你 Rust 代码的工具，_

_并在黑暗中将它们编译_ 💍


你喜欢手动管理那些需要通过 FFI 层传递的类型，好让你的代码不至于在运行时以老掉牙的方式崩溃吗？说实话，没人喜欢。Typeshare 就是来帮你卸下这个负担的！借助 `serde` 库的能力，Typeshare 是一个把你的
Rust 类型转换成 Swift、Go**、Python**、Kotlin、Scala 和 Typescript 中对应形式的工具，让你的
跨语言代码库保持同步。凭借在 FFI 两侧自动实现序列化与反序列化，Typeshare 替你干掉了所有重活。它甚至能处理泛型，并在不同语言的标准库之间轻松转换！

**几点注意事项。详见[这里](#支持的编程语言快速回顾)。

## 安装


要安装 CLI（命令行界面）：
```
cargo install typeshare-cli
```

💡注意控制台命令是 `typeshare`，而不是 `typeshare-cli`。

在你的 `Cargo.toml` 中，`[dependencies]` 下：

```toml
typeshare = "1.0.0"
```

## 使用 Typeshare
我们编写了一本书，记录了（几乎）你能做的一切。

📚[在此阅读 Typeshare 手册！](https://1password.github.io/typeshare)

要为某个目标语言生成 FFI 定义，请运行 `typeshare` 命令，并指定包含你的 Rust 代码的目录、你要生成的目标语言，以及生成的声明要写入的文件：
```
typeshare ./my_rust_project --lang=kotlin --output-file=my_kotlin_definitions.kt
typeshare ./my_rust_project --lang=swift --output-file=my_swift_definitions.swift
typeshare ./my_rust_project --lang=scala --output-file=my_scala_definitions.scala
typeshare ./my_rust_project --lang=typescript --output-file=my_typescript_definitions.ts
```

### 标注类型

在你定义的任何 struct 或 enum 上加入 `#[typeshare]` 属性，就能为所选输出语言生成该类型的定义。

```rust
// Rust type definitions

#[typeshare]
struct MyStruct {
    my_name: String,
    my_age: u32,
}

#[typeshare]
#[serde(tag = "type", content = "content")]
enum MyEnum {
    MyVariant(bool),
    MyOtherVariant,
    MyNumber(u32),
}
```
```typescript
// Generated Typescript definitions

export interface MyStruct {
    my_name: string;
    my_age: number;
}

export type MyEnum =
    | { type: "MyVariant", content: boolean }
    | { type: "MyOtherVariant", content: undefined }
    | { type: "MyNumber", content: number };
```

## 获取帮助

遇到奇怪的序列化问题？我们的过程宏给你抛出了令人困惑的错误？你想参与贡献却被现有的代码库搞晕了？（大概确实如此）还是你遇到了这份精简清单里没有列出的其他问题？请在本仓库开一个 issue，1Password 团队很乐意提供帮助！这正是我们存在的意义！

## 支持的编程语言快速回顾

- Kotlin
- Scala
- Swift
- Typescript
- Go**
- Python**（限制列表见[这里](https://github.com/1Password/typeshare/issues/217)）


如果你希望 Typeshare 为某种语言生成定义，你可以：
1. 在本仓库开一个 issue，请求你心仪的语言。
2. 实现对该语言的支持，并带着你的实现开一个 PR。我们将感激不尽！🙏

** 目前 Go 和 Python 支持仍是实验性的。如果想使用这些功能，在安装 typeshare-cli 时分别启用 `go` 或 `python` feature。

## 致谢

由 [1Password](https://1password.com/) 团队用 ❤️ 和 ☕ 打造。

### 为你的开源项目获取免费的 1Password 账号

你的团队是否需要一种安全的方式来管理开源项目的密码和其他凭据？前往我们的[另一个仓库](https://github.com/1Password/1password-teams-open-source)，即可获赠一个 1Password Teams 账号：

✨[1Password for Open Source Projects](https://github.com/1Password/1password-teams-open-source)

#### 许可证

<sup>
可在 <a href="LICENSE-APACHE">Apache License, Version
2.0</a> 或 <a href="LICENSE-MIT">MIT 许可证</a> 中任选其一获得许可。
</sup>

<br>

<sub>
除非你明确表示另有说明，否则你为包含在本 crate 中而有意提交的任何贡献（按 Apache-2.0 许可证的定义）都应按上述方式双重许可，不附加任何额外条款或条件。
</sub>
