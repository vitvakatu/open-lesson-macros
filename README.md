# Открытый урок «Макросы»

## Слайды

[Слайды в PDF](https://drive.google.com/file/d/15rPRZMfGljl5EPNuukqDFaZmU5-f6jkJ/view?usp=sharing).

## Проекты

### declarative-macros

Простой пример дедупликации повторяющегося кода с помощью декларативных макросов (macro-by-example).

```sh
cargo r --manifest-path declarative-macros/Cargo.toml
cargo expand --manifest-path declarative-macros/Cargo.toml
```

### config_parser

Пример использование библиотек [`serde`], [`serde_json`] и [`clap`] для CLI утилиты по работе с JSON данными.

```sh
cargo r --manifest-path config_parser/Cargo.toml
```

### sqlx_demo

Пример использование библиотеки [`sqlx`] для работы СУБД Sqlite.

```sh
cd sqlx_demo
export DATABASE_URL=sqlite:database.db
cargo r
```

### measure

Пример реализации простейшего процедурного макроса с нуля.

```sh
cargo r --manifest-path measure/Cargo.toml --bin example
```

## Дополнительные материалы

- [The little book of Rust macros](https://fprijate.github.io/tlborm/intro.html)
- [Macros in The Book](https://doc.rust-lang.org/book/ch20-05-macros.html)
- [Практика написания макросов](https://github.com/dtolnay/proc-macro-workshop)
