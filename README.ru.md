<p align="center">
  <img src="docs/assets/niron-readme-ru.png" alt="Niron — Читаемый код. Нативное исполнение. Самостоятельная поставка." width="640">
</p>
<p align="center"><a href="README.md">English</a> · Русский</p>
<p align="center">
  <a href="https://github.com/LuwnFM/Niron/actions/workflows/ci.yml"><img alt="Compiler checks" src="https://github.com/LuwnFM/Niron/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/LuwnFM/Niron/releases"><img alt="Release" src="https://img.shields.io/github/v/release/LuwnFM/Niron?label=release&amp;color=168a80"></a>
</p>
<p align="center">
  <img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-2575b9">
  <img alt="Linux x64" src="https://img.shields.io/badge/Linux-x64-59636e">
  <img alt="Stage" src="https://img.shields.io/badge/stage-early%20prototype-e2a54e">
  <a href="LICENSING.md"><img alt="Compiler GPL-3.0-only" src="https://img.shields.io/badge/compiler-GPL--3.0--only-168a80"></a>
</p>
<p align="center">
  <strong><a href="https://github.com/LuwnFM/Niron/releases/latest/download/Niron-Windows-x64.zip">Скачать Windows x64 (ZIP)</a></strong>
  · <a href="https://github.com/LuwnFM/Niron/releases">Релизы</a>
</p>
<p align="center">
  <a href="#установка-на-windows-x64">Быстрый старт</a> ·
  <a href="#язык">Синтаксис</a> ·
  <a href="#дорожная-карта">Roadmap</a>
</p>
<p align="center">
  <a href="https://luwnfm.github.io/Niron/ru/">Сайт</a> ·
  <a href="docs/language-core-plan.md">Спецификация</a> ·
  <a href="https://github.com/LuwnFM/Niron/issues">Issues</a> ·
  <a href="CONTRIBUTING.md">Участие</a>
</p>

**Заметки к выпуску** [v0.2.2](docs/releases/0.2.2.md)

> [!NOTE]
> Niron — ранний прототип, не стабильная спецификация. Актуальный готовый комплект: [последний опубликованный релиз](https://github.com/LuwnFM/Niron/releases/latest). Реализованные возможности и будущие предложения разделены ниже.

**Начать работу:** скачайте ZIP, распакуйте целиком, запустите `Niron-Associate.cmd` и откройте `examples/hello.niron`. Для диагностики — `Niron-Check.cmd`. Rust, Zig и C++ Build Tools для готового комплекта не нужны.

## Лицензия и авторство

**LuwnFM** — публичный псевдоним автора и сопровождающего проекта Niron.

- Компилятор и инструменты — [GPL-3.0-only](LICENSE).
- Рантайм — [Apache-2.0](runtime/LICENSE); будущая стандартная библиотека планируется под Apache-2.0.
- Примеры — [MIT](examples/LICENSE); оригинальные технические тексты — [CC BY 4.0](docs/LICENSE). Логотип регулируется отдельно.
- Программы пользователей могут быть закрытыми и коммерческими при соблюдении лицензий включённых компонентов. Нет обязательных отчислений, регистрации, рекламного упоминания или логотипа.
- [Корпоративное сотрудничество](COMMERCIAL-LICENSING.md) добровольно; [политика вклада](CLA.md), [управление](GOVERNANCE.md), [бренд](TRADEMARKS.md), [полная карта лицензий](LICENSING.md).

Новая политика относится к актуальным исходникам; ранее опубликованные бинарные комплекты не подменяются. Поставка последующих версий должна включать уведомления и соответствующие исходники. [План проверки сторонних компонентов](THIRD-PARTY.md).

## О проекте

Первый прототип компилятора языка общего назначения. Компилятор на Rust проверяет исходный код, Cranelift создаёт нативный объектный файл, а системный инструмент компоновки выпускает консольную программу. Целевая система прототипа — Windows 10 x64. Linux x64 используется для разработки и проверок.

## Быстрый пример

```text
function add(a Integer, b Integer) returns Integer
    return a + b

fn main
    print(add(20, 22))
```

```powershell
.\niron.exe run .\examples\hello.niron
```

```text
Hello from Niron!
42
```

| Принцип | Что это значит |
| --- | --- |
| Human-friendly | Читаемый синтаксис без обязательных скобок блоков и точек с запятой |
| Native-first | Машинный код, а не обязательная виртуальная машина |
| Standalone | Компилятор и средства линковки в переносимом комплекте |
| Interop-first | Нативные библиотеки и необязательные адаптеры |
| AI-friendly | Машиночитаемые ошибки и однозначная семантика |
| Behavior-first | Планируемые воспроизводимые проверки поведения программ |

## Навигация

- [Быстрый старт и Windows](#установка-на-windows-x64)
- [Что скачивать для проверки](#среды-и-компиляторы-для-проверок)
- [Язык](#язык)
- [Внешние библиотеки](#подключение-внешних-библиотек)
- [Архитектура и проверки](#архитектура-и-проверки)
- [Дорожная карта](#дорожная-карта)
- [Работа над проектом](#работа-над-проектом)
- [Референсы, исходники и инструменты](#референсы)
- [Полный архитектурный аудит и план развития](#полный-архитектурный-аудит-и-план-развития-niron-010)
- [Полная спецификация языка](docs/language-core-plan.md)

## Что реализовано

| Область | Возможности прототипа |
| --- | --- |
| Компилятор | Rust 1.93.0 и Cranelift. Нативная сборка консольных программ под Windows x64 (PE/EXE) и Linux x64 (ELF). Linux поддерживает кросс-сборку Windows EXE через Zig. |
| Язык | Функции, файловые модули, Integer/Int, Boolean/Bool, Text, Float64, Buffer, IntList, вывод типов, ветвления, циклы, проверяемая арифметика и заимствования на время вызова. |
| CLI | `check`, `build`, `run`, `launch`, `format`, `test`, `test --json`, `test --against`, `help`. |
| Проверки | Интеграционные тесты компилятора и CLI, нативный запуск примеров и сборка Windows-артефакта в GitHub Actions. |

## Установка на Windows x64

### Скачать готовый компилятор

**[GitHub Releases → Assets](https://github.com/LuwnFM/Niron/releases)** — основной канал поставки. Выберите `Niron-Windows-x64.zip` и распакуйте его целиком **один раз** в постоянную папку.

> [!IMPORTANT]
> Не скачивайте автоматические архивы **Source code (zip/tar.gz)** или отдельные CMD из папки scripts: они не содержат готового `niron.exe`. Если релиз ещё собирается, используйте [последний успешный CI](https://github.com/LuwnFM/Niron/actions/workflows/ci.yml?query=branch%3Amain): скачайте артефакт Niron-Windows-x64, затем распакуйте находящийся внутри ZIP.

```text
Niron-Windows-x64/             (папка, куда распакован ZIP)
├── niron.exe
├── Niron-Associate.cmd
├── Niron-Check.cmd
├── START-HERE.txt
├── README.md
├── toolchain/
│   ├── rust-lld.exe
│   ├── console.obj
│   ├── kernel32.lib
│   └── ucrtbase.lib
├── examples/
│   ├── hello.niron
│   ├── control.nrn
│   └── interop/
├── docs/
└── licenses/
```

При желании перед распаковкой сравните SHA-256 скачанного архива с `SHA256SUMS.txt` из Releases:

```powershell
Get-FileHash .\Niron-Windows-x64.zip -Algorithm SHA256
```

Откройте PowerShell в распакованной папке.

```powershell
.\niron.exe build .\examples\hello.niron -o hello.exe
.\hello.exe
```

```text
Hello from Niron!
42
```

Комплект включает готовый компилятор, линковщик и рантайм. Сборка и запуск обычных программ работают офлайн без Rust, Zig, Visual Studio Build Tools и Windows SDK. Скомпилированному EXE нужны системные DLL Windows, включая Universal CRT. Папка `toolchain` нужна компилятору и должна лежать рядом с `niron.exe`.

Запустите **`Niron-Check.cmd`** двойным щелчком. Скрипт проверит сборку и запуск, кириллицу, JSON-диагностику, форматирование, ошибки и внешние вызовы. Для основных проверок он использует только системный `PATH` и недоступные пути к Zig и C-компилятору. Один ZIP `Niron-Check-*.zip` содержит сводку, команды и полные stdout/stderr. Путь к ZIP появится в окне. Если Python или Java отсутствуют, соответствующие примеры будут отмечены как пропущенные.

CI проверяет комплект на Windows Server 2022 и Ubuntu 24.04. Подтверждены нативный C ABI, адаптеры Python и Java и работа переносимого комплекта без установленного toolchain. Проверка на полностью чистой Windows остаётся отдельной задачей.

### Запуск исходника двойным щелчком в Windows

Первоначальный Windows-комплект 0.1.0 не регистрировал расширения `.niron` и `.nrn`. В обновлённом комплекте:

1. Распакуйте пакет полностью в постоянную папку, сохранив `toolchain` рядом с `niron.exe`.
2. Запустите `Niron-Associate.cmd` один раз. Он регистрирует оба расширения для текущего пользователя без прав администратора.
3. Откройте доверенный исходник двойным щелчком. Компилятор соберёт и запустит программу; интерактивная консоль останется открытой до Enter.

Если Windows уже выбрала другое приложение, используйте «Открыть с помощью» и выберите Niron или `niron.exe` из нового комплекта. Скрипт не изменяет защищённый Windows UserChoice принудительно. При перемещении комплекта запустите регистрацию повторно; для удаления нашей регистрации выполните `Niron-Associate.cmd --remove`. Системный выбор приложения при необходимости изменяется вручную в настройках Windows.

Ручной запуск:

```powershell
.\niron.exe run .\examples\hello.niron
.\niron.exe launch .\examples\hello.niron
.\niron.exe .\examples\hello.niron
```

`run` не ожидает нажатия Enter. `launch` и прямой запуск файла ожидают Enter только при интерактивном вводе и выводе; CI и перенаправление вывода не блокируются. Исходники остаются текстовыми файлами, не EXE. Запускайте только доверенный код; для редактирования выбирайте текстовый редактор. Ассоциации добровольны и не устанавливают другие языки или компиляторы.

В `Niron-Check.cmd` добавлены три сценария запуска (launch, прямой путь и ошибочный исходник). В CI добавлена проверка регистрации и удаления обеих ассоциаций. Фактический двойной щелчок в Проводнике Windows 10 требует отдельного пользовательского подтверждения.

[Документация Windows: типы файлов](https://learn.microsoft.com/en-us/windows/win32/shell/fa-file-types) · [регистрация приложений](https://learn.microsoft.com/en-us/windows/win32/shell/app-registration).

## Среды и компиляторы для проверок

**Для обычного запуска Niron и базового Niron-Check.cmd требуется только готовый Windows-комплект.** Отдельные Rust, Zig, C/C++, Python и Java не обязательны. Для всех текущих 25 сценариев диагностики понадобятся Python и Java; Rust DLL поставляется готовой. Проверка регистрации расширений выполняется отдельно в CI и добровольно на ПК.

### Уже проверяемые интеграции и сборка из исходников

<details>
<summary>Развернуть таблицу · Уже проверяемые интеграции и сборка из исходников (7 строк)</summary>

| Компонент | Скачать с официального сайта | Когда требуется | Команда проверки |
| --- | --- | --- | --- |
| Python | [Windows downloads](https://www.python.org/downloads/windows/) | Необязательно; для Python-адаптера, CI использует 3.12 | `python --version` |
| Java | [Eclipse Temurin JDK 21 x64](https://adoptium.net/temurin/releases/?arch=x64&os=windows&package=jdk&version=21) | Необязательно; для Java-адаптера нужен JDK, не JRE | `java -version` |
| Rust / Cargo | [rustup](https://rustup.rs/) | Для сборки компилятора из исходников, 1.93.0 фиксируется toolchain-файлом; для готовой DLL не нужен | `rustc --version` |
| C / C++ (MSVC) и Windows SDK | [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) | Для сборки Niron из исходников под Windows; workload Desktop development with C++ | `cl` в Developer Command Prompt |
| C / C++ (GCC) | [MSYS2](https://www.msys2.org/) · [GCC](https://gcc.gnu.org/) | Альтернатива для отдельных C ABI-фикстур; Linux-сборка требует C11-компилятор; не замена MSVC для Rust MSVC | `gcc --version` |
| C / C++ (Clang) | [LLVM releases](https://github.com/llvm/llvm-project/releases) | Альтернативный C ABI-компилятор для будущих тестов | `clang --version` |
| Zig | [Zig downloads](https://ziglang.org/download/) | 0.15.2 для сборки переносимого комплекта и кросс-компиляции; не нужен пользователю ZIP | `zig version` |

</details>


При установке Python и Java добавьте их в PATH; для Java также удобно настроить JAVA_HOME. Можно указать полный путь через NIRON_PYTHON или NIRON_JAVA. Отсутствие необязательной среды отмечается как SKIP.

### Будущие интеграции: устанавливать только для соответствующего теста

<details>
<summary>Развернуть таблицу · Будущие интеграции: устанавливать только для соответствующего теста (16 строк)</summary>

| Язык / среда | Официальная загрузка | Планируемая проверка |
| --- | --- | --- |
| C# / .NET | [.NET SDK](https://dotnet.microsoft.com/download) | Native AOT / P/Invoke |
| JavaScript | [Node.js](https://nodejs.org/en/download) | IPC / Node-API |
| TypeScript | [Установка TypeScript](https://www.typescriptlang.org/download/) | Через JS; требуется Node.js для npm/tsc |
| Go | [Go downloads](https://go.dev/dl/) | cgo и экспорт C ABI; может потребоваться C-компилятор |
| D | [D downloads](https://dlang.org/download.html) | C ABI, DMD/LDC |
| Lua | [Lua downloads](https://www.lua.org/download.html) | Встраивание; официально исходники, Windows-бинарник можно собрать в CI |
| Julia | [Julia downloads](https://julialang.org/downloads/) | C API, численные библиотеки |
| Fortran | [MSYS2](https://www.msys2.org/) · [GNU Fortran](https://gcc.gnu.org/fortran/) | gfortran, ISO_C_BINDING |
| Kotlin | [Kotlin CLI](https://kotlinlang.org/docs/command-line.html) · [Kotlin releases](https://github.com/JetBrains/kotlin/releases) | JVM/JDK и Kotlin/Native |
| Swift | [Swift install](https://www.swift.org/install/) | C interop; проверять требования к Windows и SDK |
| Ruby | [Ruby downloads](https://www.ruby-lang.org/en/downloads/) · [RubyInstaller Windows](https://rubyinstaller.org/) | Runtime API, IPC |
| PHP | [PHP for Windows](https://windows.php.net/download/) | FFI и IPC |
| Dart | [Dart SDK](https://dart.dev/get-dart) | FFI |
| Assembly | [NASM](https://www.nasm.us/) · [LLVM](https://github.com/llvm/llvm-project/releases) | Объектные файлы и ABI; отдельный язык сборки Niron не требуется |
| WebAssembly | [Wasmtime](https://wasmtime.dev/) · [Releases](https://github.com/bytecodealliance/wasmtime/releases) | Перспективная отдельная среда исполнения |
| HTML/CSS | [MDN](https://developer.mozilla.org/) | Браузерные интерфейсы, не нативный ABI и не отдельная установка компилятора |

</details>


Экспериментальные языки (Vale, Valen, Austral, Mojo, P, Dafny, Gleam, Roc, Unison, Koka, Troupe и другие) изучаются по [каталогу референсов](#референсы); скачивать их для текущей диагностики не нужно. Системные требования будущих SDK и runtime нужно сверять с конкретной ОС: не все актуальные версии поддерживают Windows 10. Установка всех сред сразу не является целью. Версии и сценарии будущих тестов фиксируются при их внедрении в CI.

## Сборка из исходников

На Windows установите [Rust через rustup](https://rustup.rs/) для x64 MSVC с [компонентами сборки C++](https://visualstudio.microsoft.com/visual-cpp-build-tools/) и добавьте [Zig 0.15.2](https://ziglang.org/download/) в PATH. Файл `rust-toolchain.toml` выбирает Rust 1.93.0, а `Cargo.lock` фиксирует зависимости.

```powershell
cargo build --locked
.\target\debug\niron.exe check examples\hello.niron --json
.\target\debug\niron.exe build examples\hello.niron -o hello.exe
.\hello.exe
```

На Linux x64 для нативной сборки нужен C-компилятор с поддержкой C11 и проверяемой арифметики, например GCC или Clang. Для вывода Windows EXE из Linux нужен Zig.

```sh
cargo run --locked -- run examples/control.nrn
cargo run --locked -- build examples/hello.niron --target windows-x64 -o hello.exe
```

`NIRON_ZIG` задаёт путь к Zig, а `CC` — путь к C-компилятору для Linux. `build` сохраняет EXE или ELF по указанному пути. `run` собирает временный исполняемый файл для текущей платформы и передаёт его код завершения. `check` проверяет синтаксис и типы без линковщика.

## Форматирование

```sh
cargo run --locked -- format examples/control.nrn
cargo run --locked -- format examples/control.nrn --check
```

`format` проверяет синтаксис и выводит отформатированный текст в stdout. Комментарии, сокращения, текстовые литералы, BOM и переводы строк сохраняются. `--check` возвращает код 0 при совпадении и 1, если нужны изменения или в исходнике есть синтаксическая ошибка.

## Язык

```text
function Niron returns Text
    return "Hello from Niron!"

fn main
    print(Niron())
    let result = 6 * 7
    prnt(result)
```

- Основное расширение исходников — `.niron`, короткое — `.nrn`. В [examples](examples) есть файлы обоих форматов.
- Точка входа `main` объявляется без параметров и результата. Вызовы всегда используют скобки. Сигнатура с параметрами выглядит как `function add(left Integer, right Integer) returns Integer`.
- Четыре пробела открывают уровень вложенности. Пустые строки и комментарии с `#` пропускаются. Поддерживаются LF и CRLF.
- `let` объявляет неизменяемую локальную привязку, `variable` и `var` — изменяемую. Тип выводится при инициализации. Области видимости задаются блоками. Имена чувствительны к регистру.
- Типы значений — `Integer` (i64), `Boolean` и `Text` (UTF-8). Порядок вычисления операндов и аргументов слева направо. Деление целых округляет к нулю. Ошибка переполнения обозначается `R001`, деления или остатка по нулю — `R002`.
- `if`, `else`, `while` и `return` управляют выполнением. Условия требуют `Boolean`. Проверка возврата считает цикл потенциально пропущенным.
- Короткие формы: `Integer` → `Int`, `Boolean` → `Bool`, `function` → `fn`, `variable` → `var`, `public` → `pub`, `print` → `prnt`. Справку можно открыть любым именем, например `niron help Int` или `niron help pub`.

`check --json` возвращает поле `ok`, путь и массив диагностик с кодом, сообщением и диапазоном. Строки и столбцы отсчитываются от единицы, столбцы измеряются в символах Unicode, конец диапазона исключается. Успех — код процесса 0, ошибка исходника или арифметики — 1, ошибка вызова инструмента или линковки — 2. Файловые модули, бинарный ввод-вывод и именованные тесты доступны; работа с микрофоном остаётся в [дорожной карте](docs/language-core-plan.md).

## Подключение внешних библиотек

```text
extern function sample_add(left Integer, right Integer) returns Integer

fn main
    print(sample_add(19, 23))
```

```powershell
.\niron.exe build .\examples\interop\native.nrn --library .\examples\interop\niron_demo_bridge.lib -o native.exe
Copy-Item .\examples\interop\niron_demo_bridge.dll .
.\native.exe
```

Windows принимает объектный файл, статическую библиотеку или импортную `.lib`. DLL из примера положите рядом с готовым EXE. Для Linux цель и входные библиотеки должны соответствовать ELF x64. Флаг `--library` можно повторять. `check` проверяет сигнатуру, а `build` проверяет, что линковщик нашёл символ.

- **Rust и C-совместимые библиотеки.** Сигнатура должна совпадать с экспортом C ABI. `Integer` соответствует знаковому `int64_t` / `i64`. Float64 соответствует C double/Rust f64. Результат может быть Integer, Float64 или отсутствовать. Название объявления совпадает с именем символа. Строки, указатели, колбэки и структуры остаются следующими этапами ABI.
- **Python и Java.** Готовые примеры в [examples/interop](examples/interop) вызывают библиотеки через адаптер на Rust, который запускает установленный Python 3.8+ или JDK 11+ отдельным процессом. Имена программ берутся из `PATH` либо из `NIRON_PYTHON` / `NIRON_JAVA`. Для Java положите `Bridge.java` рядом с EXE. Это примеры адаптеров, использующие стандартные библиотеки Python и Java. Прямые импорты Python-пакетов и JAR в синтаксисе Niron запланированы отдельно.

## Архитектура и проверки

`syntax.rs` строит дерево с координатами. `semantics.rs` проверяет типы и связывает ссылки с локальными переменными и функциями. `codegen.rs` переводит проверенное дерево в Cranelift IR и выпускает COFF или ELF. `runtime/console.c` реализует точку входа, печать и проверяемую арифметику. В Windows-консоль текст отправляется через Unicode API, а при перенаправлении — как UTF-8.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```


### Разработка ядра 0.2: первый этап

Фронтенд разделён на AST, лексер, парсер и форматтер. Типизированное HIR выделено отдельно от семантической проверки и генерации кода, типы локальных слотов сохраняются. В локальных переменных и вызовах Niron `Boolean` представлен одним байтом, `Integer` — знаковым 64-битным числом, а `Text` и `Buffer` — нативными указателями. Внешний C ABI поддерживает знаковые 64-битные целые и числа с плавающей точкой binary64. Файловые модули, владение коллекциями и Text с подсчётом ссылок доступны экспериментально. Исключительные заимствования Buffer и IntList на время вызова доступны; разделяемые ссылки, generics и async запланированы. [Критерии развития](docs/design-growth.md).


### Несколько исходных файлов (версия в разработке)

Компилятор объединяет явно переданные файлы в одну единицу компиляции без изменения существующего синтаксиса функций:

```text
niron check main.niron --source helpers.nrn --json
niron run main.niron --source helpers.nrn
niron build main.niron --source helpers.nrn -o app.exe
```

Повторяйте `--source` для добавления файлов. Объявления собираются до проверки тел, пока используют одно пространство имён функций; на весь набор файлов требуется ровно одна корректная main. Нет неявного сканирования каталогов и разрешения пакетов. Форматтер работает с отдельным файлом. JSON указывает файл ошибки в `file`, а для связанного места другого файла добавляет `diagnostics[0].related_file`. Старые координаты и коды завершения сохраняются. Повторные канонические пути и выходной файл, совпадающий с исходником, отклоняются. Чтобы загрузить отдельный модуль автоматически, используйте `import "math.nrn" as math` и вызывайте объявленные в нём `public fn`, например `math.add(20, 22)`. [Синтаксис и пример файловых модулей](docs/multifile.ru.md#экспериментальные-файловые-модули).

### Владение буфером (экспериментально)

```text
fn next_byte(bytes Buffer) returns Int
    return buffer_pop(bytes)

fn main
    var bytes = buffer()
    buffer_push(bytes, 42)
    print(next_byte(move bytes))
```

Параметр `Buffer` принимает владение. `move bytes` передаёт существующий буфер. В аргументе также можно создать новый буфер или получить его из функции с `returns Buffer`. Переменной `var` можно присвоить новый буфер после перемещения или заменить текущий. Компилятор выдаёт E116, если буфер мог быть перемещён. При выходе из блока или возврате оставшиеся буферы освобождаются. [Пример с ветвлениями, циклом и возвратом владельца](examples/ownership.nrn).

### Исключительное заимствование на время вызова

```text
fn append(bytes borrow Buffer, value Int)
    buffer_push(bytes, value)

fn main
    var bytes = buffer()
    append(borrow bytes, 42)
    print(buffer_pop(bytes))
```

Заимствованный параметр не принимает владение. Его нельзя переместить, сохранить как нового владельца или вернуть как ссылку. Другие аргументы не могут обращаться к той же заимствованной коллекции. Вложенное заимствование разрешено. [Правила и проверки](docs/core-0.2.2.ru.md#заимствования-на-время-вызова).

### Файлы и типизированный статус

`file_read(path, bytes)` добавляет байты в именованный Buffer. `file_write(path, bytes)` создаёт или очищает выходной файл и записывает байты в порядке добавления. Оба вызова используют буфер на время операции и возвращают `FileStatus`. Результат можно сравнить с `FileStatus.ok` или обработать `not_found`, `permission_denied`, `invalid_path` и `io_error`. При ошибке чтения буфер сохраняется. При ошибке записи файл может остаться частичным. Относительный путь отсчитывается от рабочего каталога программы. [Пример копирования бинарного файла](examples/files.nrn).

### Числа, текст, коллекции и тесты

`Float64` принимает десятичные литералы вроде `1.25` и поддерживает арифметику и сравнения IEEE 754. Неявного преобразования из `Int` нет. `to_float64(Integer)` округляет до ближайшего binary64, при равенстве — к чётному; `to_integer(Float64)` (кратко `to_int`) отбрасывает дробную часть к нулю. NaN, бесконечности и выход за диапазон приводят к R009. `Text` хранит неизменяемый UTF-8. `+` соединяет строки, `length` или `len` считает кодовые точки Unicode, а `text_bytes` — байты кодировки.

`int_list()` создаёт `IntList` с одним владельцем. Для работы с именованным списком есть `list_push`, `list_pop`, `list_get` и `list_set`. Индексы начинаются с нуля. `length` также считает элементы списка или байты в `Buffer`. При выходе за границы или извлечении из пустого списка программа завершается с ошибкой R008.

Тест задаётся как `test name`, проверка внутри него — `assert(condition)`. Все тесты примера запускаются командой `niron test examples/core-tests.nrn`. `--filter` выбирает тесты по части имени, `--json` выводит структурированный отчёт. Каждый тест работает в отдельном процессе и временном каталоге. Файлу, содержащему только тесты, функция `main` не нужна.

[Исполняемый пример](examples/core.nrn) · [Набор тестов](examples/core-tests.nrn)

### Прототип Behavior-first

```powershell
$report = niron test examples/core-tests.nrn --json
[IO.File]::WriteAllText((Join-Path $PWD 'baseline.json'), ($report -join "`n"), [Text.UTF8Encoding]::new($false))
niron test examples/core-tests.nrn --against baseline.json --json
```

Сохраните отчёт до изменений. Сопоставляются уникальные имена тестов, код завершения и вывод UTF-8. Отдельно показываются изменения наблюдений, определения теста, удалённые и новые тесты. Это не песочница, не формальное доказательство и не автоматическое сравнение Git-версий. [Правила сравнения](docs/core-0.2.2.ru.md#сравнение-поведения).

### Вычислительная универсальность (контрольная точка разработки)

Ограниченный локальный байтовый буфер создаётся через `var tape = buffer()`. Операции: `buffer_push(tape, 42)`, `buffer_pop(tape)`, `buffer_empty(tape)`. Два независимых расширяемых буфера вместе с существующим управлением моделируют ленту машины Тьюринга в идеализированной модели памяти. На этапе 0.1.2 реализация прошла нативные тесты, проверки очистки санитайзерами и проверку переносимого комплекта. В 0.2.0 добавлены файловые модули и передача владения буфером; общая модель заимствований остаётся в плане. [Доказательство, ограничения и тесты](docs/computability.ru.md) · [English](docs/computability.en.md).

## Риск усложнения языка

Главный риск роста Niron — при добавлении владения памятью, обобщённых типов и асинхронности потерять Python-подобную простоту. Сначала проектируем минимальную модель владения и представление типов, затем вводим generics и async поэтапно. Безопасность и однозначность обязательны; обычный код не должен требовать лишних аннотаций. Для каждого нового механизма проверяем прикладные примеры, негативные тесты, диагностику, ресурсы, ABI, форматирование и производительность.

[Критерии развития языка](docs/design-growth.md) · [English](docs/design-growth.en.md).

## Дорожная карта

<details>
<summary>Развернуть таблицу · Дорожная карта (7 строк)</summary>

| Этап | Статус | Критерий готовности |
| --- | --- | --- |
| 0. Грамматика и примеры | Работает в прототипе | Примеры и тесты фиксируют объявления, вызовы, отступы, ветвления, циклы и согласованные сокращения. |
| 1. Первый EXE | Переносимый комплект проверен на Windows 10 x64 | Подтверждены сборка, запуск, кириллица и коды завершения. Дополнительная проверка на полностью чистой установке Windows остаётся открытой. |
| 2. Ядро и инструменты | Предварительная реализация | Типы, ветвления, `check`, `format` и именованные сценарии `niron test` работают. |
| 3. Ресурсы и файлы | Частично | Работают файловые модули, владение буферами, исключительное заимствование на время вызова и ввод-вывод с FileStatus. Общие типизированные результаты и файловые дескрипторы запланированы. Проверить освобождение ресурсов при обычном выходе и ошибке, а также запрет использования после перемещения. |
| 4. Микрофон и WAV | Запланировано | Записать пять секунд, показать уровень и сохранить WAV. Проверить реальное устройство, тестовый источник и ошибки открытия и сохранения. |
| 5. Бот и сравнение поведения | Прототип сравнения | Доступно сравнение наблюдений именованных тестов. Команда и расписание с подменяемыми часами и полное сравнение Git-версий остаются в плане. |
| 6. Платформы и C ABI | Работают внешние вызовы Integer/Float64 через C ABI | Прогнать один комплект прикладных и семантических тестов на Windows и Linux. Зафиксировать границу C ABI, владение параметрами и способ передачи ошибок. |

</details>


[Полный план языка](docs/language-core-plan.md) содержит правила синтаксиса, открытые решения и критерии прикладных проверок.

## Работа над проектом

1. Выберите этап и найдите соответствующее правило в [плане ядра](docs/language-core-plan.md). Если правило ещё открыто, опишите предлагаемое поведение и пример до изменения синтаксиса или семантики.
2. При правке языка проверьте путь от разбора в `src/syntax.rs` до проверки типов в `src/semantics.rs` и нативного кода в `src/codegen.rs`. CLI находится в `src/main.rs`, интеграционные проверки — в `tests/cli.rs`.
3. Зафиксируйте изменение поведения исполняемым примером или регрессионным тестом. Для новой ошибки проверьте её код и позицию. При изменении форматтера проверьте повторное форматирование и сохранение поведения программы.
4. Перед PR запустите команды из раздела [«Архитектура и проверки»](#архитектура-и-проверки). В PR укажите этап, изменившееся поведение, команды и платформы, на которых прошли проверки. Для передачи задачи другому участнику или ИИ укажите также конкретный коммит, файлы и оставшиеся проверки.

## Референсы

Подробные таблицы можно раскрывать по необходимости. На узком экране широкие таблицы и длинные строки кода прокручиваются внутри соответствующего блока средствами GitHub.

### Troupe

Troupe — исследовательский язык для конкурентного и распределённого программирования с динамическим контролем потоков информации. При проектировании конкурентности Niron он служит референсом для передачи сообщений между процессами и правил доступа к передаваемым данным. [Сайт языка](https://troupe.cs.au.dk/) · [Руководство](https://troupe.cs.au.dk/userguide.pdf) · [Репозиторий GitHub](https://github.com/TroupeLang/Troupe) · [Исходники компилятора](https://github.com/TroupeLang/Troupe/tree/v2-master/compiler) · [Тесты](https://github.com/TroupeLang/Troupe/tree/v2-master/tests)

[Академические референсы в плане](docs/language-core-plan.md#91-академические-референсы-идей) связывают Jif, Flow Caml, ATS, Epigram, Beluga, EnerJ, Quipper и Esterel со сценариями проверки безопасности, типов, обработки звука и событий.

[Референсы инструментов и платформ](docs/language-core-plan.md#92-референсы-инструментов-платформ-и-библиотек) описывают Dart, Swift, шейдерный Slang, Iron и Rust-движок Cera из репозитория `hyeons-lab/cera`.

Iron служит референсом для явного освобождения ресурсов через `defer free` и поставки рантайма для кросс-сборки. Сравнение закреплено в плане на сценарии записи WAV. [Сайт Iron](https://www.ironlang.dev/) · [Репозиторий](https://github.com/victorl2/iron-lang)

[Julia в дорожной карте](docs/language-core-plan.md#93-julia) — референс для расчёта уровня WAV и отдельных замеров первого запуска и повторной обработки. [Документация Julia](https://docs.julialang.org/en/v1/) · [Исходники](https://github.com/JuliaLang/julia)

[D в плане ядра](docs/language-core-plan.md#94-d-dlang) — референс для C ABI, явного контроля выделений и вычислений на этапе компиляции.

### Каталог исходников: Исходники языков и куда в них смотреть

Ссылки ведут на реализации, спецификации или тесты. Каталог нужен для сверки конкретных решений. Например, можно сравнить, как два парсера хранят координаты ошибки, и зафиксировать свой вариант вместе с тестом. Перед заимствованием кода проверяем лицензию конкретного файла и фиксируем версию источника.

<details>
<summary>Развернуть таблицу · Каталог исходников: Исходники языков и куда в них смотреть (24 строк)</summary>

| Референс | Исходники | Первый вопрос к исходникам |
| --- | --- | --- |
| Python | [CPython](https://github.com/python/cpython) | Как грамматика, лексер и тесты задают отступы и сообщения о синтаксисе? Начать с `Grammar`, `Parser` и тестов языка |
| Go | [golang/go](https://github.com/golang/go) | Как разделены разбор и проверка типов, и как организованы тесты ошибок? Начать с `src/go` и `src/cmd/compile` |
| Rust | [rust-lang/rust](https://github.com/rust-lang/rust) · [руководство по компилятору](https://github.com/rust-lang/rustc-dev-guide) | Как диагностика связывает несколько позиций исходника и как устроены тесты ошибок компиляции? |
| Java | [OpenJDK](https://github.com/openjdk/jdk) | Как организованы javac, его тесты и инструменты поставки? |
| JavaScript | [ECMAScript](https://github.com/tc39/ecma262) · [V8](https://github.com/v8/v8) | Сверять отдельно правила языка и решения конкретного движка |
| TypeScript | [microsoft/TypeScript](https://github.com/microsoft/TypeScript) | Как проверка имён и типов используется редактором и компилятором? |
| HTML | [WHATWG HTML](https://github.com/whatwg/html) · [Web Platform Tests](https://github.com/web-platform-tests/wpt) | Как превратить неоднозначный случай синтаксиса в общий тест совместимости? |
| C и C++ | [LLVM и Clang](https://github.com/llvm/llvm-project) · [зеркало GCC](https://github.com/gcc-mirror/gcc) · [chibicc](https://github.com/rui314/chibicc) | У Clang и GCC изучить границу с линковщиком. У маленького chibicc — компактный путь от дерева до результата |
| D (Dlang) | [Компилятор DMD](https://github.com/dlang/dmd) · [Phobos](https://github.com/dlang/phobos) | Как проверяются вызовы C, ограничения `@nogc` и вычисление функций на этапе компиляции? |
| Vale | [ValeLang/Vale](https://github.com/ValeLang/Vale) | Как выражены владение и ссылки с поколениями? Репозиторий архивный |
| Valen | [valen-lang/Valen](https://github.com/valen-lang/Valen) | Где проходит экспериментальная граница между Valen и Rust? |
| Austral | [austral/austral](https://github.com/austral/austral) | Как выглядят тесты линейных типов и ошибок владения? |
| Mojo | [modular/modular](https://github.com/modular/modular) | В опубликованном дереве `Mojo` искать компилятор и `Mojo/stdlib`. Сверять по версии правила передачи параметров |
| Zig | [актуальный репозиторий на Codeberg](https://codeberg.org/ziglang/zig) · [страница переезда](https://ziglang.org/news/migrating-from-github-to-codeberg/) | Как устроены аллокаторы и тесты поведения? GitHub-репозиторий указывает на переезд |
| P | [p-org/P](https://github.com/p-org/P) | Что содержит воспроизводимая трасса и как она связана с тестовым сценарием? |
| Dafny | [dafny-lang/dafny](https://github.com/dafny-lang/dafny) | Как показать ошибку контракта и указать, какое свойство нарушено? |
| Gleam | [gleam-lang/gleam](https://github.com/gleam-lang/gleam) | Как фронтенд организует диагностику и правила типов для ожидаемых ошибок? |
| Roc | [roc-lang/roc](https://github.com/roc-lang/roc) | Где приложение получает операции ввода-вывода от платформы? |
| Unison | [unisonweb/unison](https://github.com/unisonweb/unison) | Как привязать результаты проверки к зависимостям теста? |
| Nushell | [nushell/nushell](https://github.com/nushell/nushell) | Как представить запись или таблицу и сохранить структуру при передаче между командами? |
| Wren | [wren-lang/wren](https://github.com/wren-lang/wren) | Какой минимум нужен на границе между приложением и сценарием? |
| Koka | [koka-lang/koka](https://github.com/koka-lang/koka) | Как проверяющий код различает вычисления и эффекты? |
| Julia | [JuliaLang/julia](https://github.com/JuliaLang/julia) · [Устройство JIT](https://docs.julialang.org/en/v1/devdocs/jit/) | Как компилятор специализирует методы под типы аргументов, передаёт код LLVM и повторно использует результаты компиляции? |
| Troupe | [Репозиторий TroupeLang/Troupe](https://github.com/TroupeLang/Troupe) · [исходники компилятора](https://github.com/TroupeLang/Troupe/tree/v2-master/compiler) · [тесты](https://github.com/TroupeLang/Troupe/tree/v2-master/tests) | Как проверка меток данных взаимодействует с отправкой и получением сообщений? Сопоставить правила языка с их реализацией в рантайме и тестами |

</details>


Для первого прохода хватит CPython по отступам, chibicc и [Crafting Interpreters](https://github.com/munificent/craftinginterpreters) по структуре фронтенда, Rust по диагностике и P по повтору сценария. Для нативной части основная отправная точка — [Cranelift в Wasmtime](https://github.com/bytecodealliance/wasmtime/blob/main/cranelift/README.md).

#### Академические референсы идей

Эти языки помогают проверить отдельные решения для Niron. Включение идеи в дорожную карту зависит от того, можно ли выразить полезный сценарий и проверить его на примерах проекта.

<details>
<summary>Развернуть таблицу · Академические референсы идей (8 строк)</summary>

| Язык | Идея и границы | Что проверить в Niron | Источники |
| --- | --- | --- | --- |
| Jif | Расширяет Java метками потоков информации. Политика метки задаёт владельца и допустимых читателей. Основной анализ проходит при компиляции, а часть проверок поддерживает среда исполнения | Когда появятся библиотеки и бот, выделить границы между данными команды, логом и внешней отправкой. Сравнить политику доступа к данным с правом запустить команду | [Cornell, проект и исходники](https://research.cs.cornell.edu/jif/) · [Метки в Jif](https://www.cs.cornell.edu/jif/doc/jif-3.3.0/language.html) |
| Flow Caml | Расширяет OCaml статическим выводом потоков информации. Анализ учитывает и прямую передачу значения, и зависимость от условия с закрытыми данными | Смоделировать, можно ли вывести секрет в лог через явную передачу или через ветвление. Сравнить объём аннотаций с Jif и момент проверки с Troupe | [Проект и дистрибутив](https://www.normalesup.org/~simonet/soft/flowcaml/) · [Руководство INRIA](https://gallium.inria.fr/~simonet/soft/flowcaml/manual/) |
| ATS | Сочетает зависимые и линейные типы. Программа может предъявить доказательство, что индекс лежит в границах массива или что ресурс использован по правилам. Гарантии соответствуют записанным свойствам | На аудиобуфере проверить длину, допустимый диапазон отсчётов и единственного владельца. Начать с небольшого инварианта и измерить, сколько дополнительных аннотаций он требует | [Boston University](https://www.cs.bu.edu/~hwxi/atslangweb/) · [ATS2/Postiats](https://github.com/githwxi/ATS-Postiats) |
| Epigram | Исследовательский функциональный язык с зависимыми типами, интерактивной проверкой и сопоставлением с образцом, которое уточняет типы в ветках | Посмотреть, как тип состояния помогает показать допустимые переходы записи и объяснить недостижимые варианты пользователю | [McBride и McKinna, The view from the left](https://www.cambridge.org/core/journals/journal-of-functional-programming/article/view-from-the-left/F8A44CAC27CCA178AF69DD84BC585A2D) |
| Beluga | Функциональный язык для формальных систем. Контекстные типы позволяют представлять термы вместе с их свободными переменными и писать машинно-проверяемые доказательства | Когда стабилизируется проверка типов, описать небольшое подмножество ядра и проверить, сохраняется ли тип при подстановке значения | [McGill, проект и руководство](https://complogic.cs.mcgill.ca/beluga/) · [Исходники и примеры](https://github.com/Beluga-lang/Beluga) |
| EnerJ | Разделяет точные и приближённые данные аннотациями Java. Опубликованные оценки экономии получены на симуляции оборудования, которое допускает приближённые операции | Сделать оценку уровня звука отдельной операцией с измеряемой погрешностью. Проверять метаданные WAV, границы буферов и ошибки записи точно | [University of Washington, проект](https://sampa.cs.washington.edu/research/approximation/enerj.html) · [Статья PLDI](https://ready.cs.washington.edu/~luisceze/publications/Enerj-pldi2011.pdf) |
| Quipper | Встроенный в Haskell язык строит и преобразует квантовые схемы. Подсчёт ресурсов схемы на обычном компьютере и моделирование её выполнения — задачи разной стоимости | Изучить разделение построения, проверки и оценки стоимости промежуточного представления. Для проекта использовать измерения собственных операций и аудиобуферов | [Документация и исходники Quipper](https://mathstat.dal.ca/~selinger/quipper/doc/) · [Статья PLDI](https://www.mathstat.dal.ca/~selinger/papers/papers/pldi154-green.pdf) |
| Esterel | Синхронный реактивный язык. События одного логического такта обрабатываются по правилам причинности. Гарантии реальных сроков выполнения зависят от целевой реализации и измерений | Задать порядок обработки, когда окончание записи и нажатие «Стоп» приходят в одном такте. В тесте подменять часы и воспроизводить обе ситуации | [Руководство Esterel](https://www.college-de-france.fr/sites/default/files/documents/gerard-berry/UPL8106359781114103786_Esterelv5_primer.pdf) · [Исходники Columbia Esterel Compiler](https://www1.cs.columbia.edu/~sedwards/cec/) |

</details>


#### Референсы инструментов, платформ и библиотек

<details>
<summary>Развернуть таблицу · Референсы инструментов, платформ и библиотек (5 строк)</summary>

| Проект | Что смотреть | Что проверить в Niron | Источники |
| --- | --- | --- | --- |
| Dart | Строгие гарантии null safety и интерфейс компиляции самостоятельного EXE. В SDK изучить фронтенд и проверки языка | Сравнить путь от первого исходника до запуска EXE. Когда появится модель отсутствующих значений, проверить вывод типов и диагностику | [Null safety](https://dart.dev/null-safety) · [dart compile](https://dart.dev/tools/dart-compile) · [Dart SDK](https://github.com/dart-lang/sdk) |
| Swift | Семантика значений у структур и перечислений, условные требования протоколов и инструменты установки на Windows | При добавлении коллекций сформулировать ожидаемое поведение копий. Сверить, что первым сообщением об ошибке сборки можно воспользоваться без опыта настройки Windows toolchain | [Структуры и классы](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/classesandstructures/) · [Swift на Windows](https://www.swift.org/install/windows/) · [Компилятор Swift](https://github.com/swiftlang/swift) |
| Slang | Шейдерный язык. Интерфейсы и обобщённые функции описывают требования к типам, компилятор поддерживает несколько форматов вывода. Автоматическое дифференцирование — отдельная возможность | Сравнить диагностику ограничений типов и разделение общего представления с кодом целевых бэкендов, когда появится второй практически используемый бэкенд | [Справочник Slang](https://docs.shader-slang.org/en/latest/) · [Компилятор shader-slang/slang](https://github.com/shader-slang/slang) |
| Iron | Нативная компиляция через C, явное освобождение памяти с `defer free`, типизированные каналы и запуск задач. Для кросс-сборки используется отдельный комплект рантайма | На этапе ресурсов сравнить отложенное освобождение Iron с очисткой при выходе из области в Niron. В примере с микрофоном проверить обычный выход и ошибку записи. При улучшении поставки сравнить, какие компоненты нужны для сборки Windows EXE и для его запуска | [Сайт Iron](https://www.ironlang.dev/) · [Сборка проектов](https://www.ironlang.dev/guide/) · [Исходники компилятора](https://github.com/victorl2/iron-lang) |
| Cera (hyeons-lab) | Rust-движок инференса с отдельным CLI и выбором CPU или ускорителя. В README описаны автоматический выбор, явный выбор и ошибки при недоступной конфигурации | Для будущих адаптеров Niron перенять идею явных режимов выбора бэкенда и тестировать каждый режим отдельно | [Исходники и README](https://github.com/hyeons-lab/cera) · [Манифест CLI](https://github.com/hyeons-lab/cera/blob/main/cera-cli/Cargo.toml) |

</details>


#### Julia

Julia — высокоуровневый динамический язык для численных вычислений, анализа данных, моделирования и машинного обучения. Авторы из сообщества исследователей MIT публично представили язык в 2012 году. Они стремились сократить разрыв между исследовательским прототипом и производительным кодом, известный как «проблема двух языков». [Объявление 2012 года](https://www.julialang.org/blog/2012/02/why-we-created-julia/) · [История проекта в MIT CSAIL](https://www.csail.mit.edu/news/csails-julia-programming-language-launches-version-10)

- **Производительность и запись формул.** Julia специализирует методы под конкретные типы и компилирует их в машинный код через LLVM. Скорость численных циклов зависит от стабильности типов и выделений памяти. В формулах и идентификаторах можно использовать Unicode, например `α` и `β`. [JIT](https://docs.julialang.org/en/v1/devdocs/jit/) · [Производительность](https://docs.julialang.org/en/v1/manual/performance-tips/) · [Ввод Unicode](https://docs.julialang.org/en/v1/manual/unicode-input/)
- **Множественная диспетчеризация и параллелизм.** Метод выбирается по типам всех позиционных аргументов. Это позволяет, например, задать разные реализации одной численной операции для разных представлений массивов. Для параллельной работы есть потоки и распределённые процессы, а вычисления на GPU поддерживает экосистема JuliaGPU. [Методы](https://docs.julialang.org/en/v1/manual/methods/) · [Параллельные вычисления](https://docs.julialang.org/en/v1/manual/parallel-computing/) · [JuliaGPU](https://juliagpu.org/)
- **Интеграция и применение.** C и совместимый код Fortran вызываются через нативный интерфейс `@ccall` или `ccall`. Доступ к Python даёт отдельный пакет PythonCall.jl, а стоимость вызова зависит от обмена данными между средами. Типичные примеры экосистемы — DifferentialEquations.jl для моделирования, DataFrames.jl для табличных данных и Flux.jl для машинного обучения. [C и Fortran](https://docs.julialang.org/en/v1/manual/calling-c-and-fortran-code/) · [PythonCall.jl](https://juliapy.github.io/PythonCall.jl/stable/pythoncall/) · [DifferentialEquations.jl](https://docs.sciml.ai/DiffEqDocs/stable/) · [DataFrames.jl](https://dataframes.juliadata.org/stable/) · [Flux.jl](https://fluxml.ai/Flux.jl/stable/)
- **Задержка первого вызова.** Загрузка пакетов и компиляция методов могут заметно увеличить время до первого результата. С Julia 1.9 предкомпиляция пакетов может кэшировать машинный код и сокращать эту задержку. Измерения зависят от пакетов и состояния кэша. [Julia 1.9](https://www.julialang.org/blog/2023/04/julia-1.9-highlights/)

Для Niron Julia будет референсом численного API. Когда появятся числа с плавающей точкой и аудиобуферы, сравнить удобство расчёта пикового уровня и RMS на одних и тех же PCM-отсчётах. Сверить результаты в пределах заданной погрешности. Время от запуска до первого результата измерить отдельно от скорости повторной обработки в уже запущенном процессе.

#### D (Dlang)

D — статически типизированный системный язык с нативной компиляцией. Уолтер Брайт начал работу в 1999 году и опубликовал первую версию в 2001 году. Позже к разработке присоединился Андрей Александреску. Целью было сохранить производительность и низкоуровневые возможности C и C++ и сделать повседневный код проще. [История языка от авторов](https://erdani.org/research/hopl.pdf)

- **Нативная компиляция.** Компиляторы D выпускают машинный код без обязательной виртуальной машины. Программы могут напрямую работать с указателями и памятью, а полнофункциональные сборки используют рантайм D. [Спецификация D](https://dlang.org/spec/spec.html) · [BetterC](https://dlang.org/spec/betterc.html)
- **Управление памятью.** По умолчанию D использует сборщик мусора. Для отдельных участков можно применять ручное управление памятью и `@nogc`, которое запрещает операции и вызовы, способные выделять память через GC. `GC.disable()` приостанавливает обычные автоматические сборки. Выделения через GC и сборка в исключительных случаях остаются возможны. Режим `-betterC` позволяет собирать подмножество D с рантаймом C. [Управление памятью](https://dlang.org/spec/garbage.html) · [Атрибуты функций](https://dlang.org/spec/function.html) · [`GC.disable()`](https://dlang.org/library/core/memory/gc.disable.html) · [BetterC](https://dlang.org/spec/betterc.html)
- **Совместимость с C.** Через `extern(C)` можно вызывать функции C по их ABI. ImportC позволяет компилировать и импортировать поддерживаемые C-файлы как модули. [Интерфейс с C](https://dlang.org/spec/interfaceToC.html) · [ImportC](https://dlang.org/spec/importc)
- **Метапрограммирование.** Шаблоны описывают обобщённый код, а CTFE позволяет вызывать подходящие функции там, где компилятору нужно вычислить значение, например в константе или размере статического массива. [Шаблоны](https://dlang.org/spec/template.html) · [CTFE](https://dlang.org/spec/function.html#interpretation)

В эпоху D1 несовместимые библиотеки Phobos и Tango разделили экосистему. В D2 общий рантайм отделили от стандартной библиотеки. Модель с GC по умолчанию усложняла использование библиотечного кода там, где важны контролируемые выделения и задержки. Rust позднее предложил подход с проверяемым владением и безопасностью памяти без обязательного GC. [История D](https://erdani.org/research/hopl.pdf) · [Документация GC](https://dlang.org/library/core/memory.html) · [Владение в Rust](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)

D применялся в серверном ПО, научных вычислениях, утилитах и играх. Remedy Entertainment использовала D в Quantum Break, а eBay опубликовала набор утилит `tsv-utils` для обработки больших табличных данных. [Области применения D](https://dlang.org/areas-of-d-usage.html) · [Доклад Remedy](https://dconf.org/2016/talks/watson.html) · [eBay/tsv-utils](https://github.com/eBay/tsv-utils)

Для Niron первый практический вопрос — как выразить на границе C ABI, кто выделяет и освобождает буфер. Сравним вызов одной C-библиотеки из D и Niron по объёму обвязки, диагностике и проверке ошибки. Для аудио отдельно измерим число выделений и задержку обработки блока. ImportC и CTFE остаются референсами для последующих экспериментов.

### Инструменты и нерешённые технические вопросы: Что ещё нужно определить до реализации

<details>
<summary>Развернуть таблицу · Инструменты и нерешённые технические вопросы: Что ещё нужно определить до реализации (9 строк)</summary>

| Пробел | Полезные проекты | Как закрыть пробел |
| --- | --- | --- |
| Исполняемая грамматика и правила отступов | [Crafting Interpreters](https://github.com/munificent/craftinginterpreters), [Chumsky](https://github.com/zesterer/chumsky) | Сначала ручной парсер и небольшой набор тестов с вложенными блоками, CRLF и ошибочным отступом. Chumsky — кандидат, если ручное восстановление после ошибки станет заметно сложнее |
| Критерий качества диагностики | [Miette](https://github.com/zkat/miette), [Insta](https://github.com/mitsuhiko/insta) | Завести собственную модель ошибки с кодом, диапазонами и подсказкой. Miette — кандидат для отображения, Insta — для сравнения текста и JSON с ожидаемым выводом |
| Маршрут Windows EXE | [Cranelift](https://github.com/bytecodealliance/wasmtime/blob/main/cranelift/README.md), [LLD в LLVM](https://github.com/llvm/llvm-project), [поддержка Windows в LLD](https://lld.llvm.org/windows_support.html) | Проверить минимальный Windows x64 объект и линковку. Зафиксировать точку входа, нужные библиотеки и отдельно проверить запуск на чистой Windows 10. Рабочая сборка на CI и запуск на Windows 10 проверяют разные условия |
| Повторяемая сборка и артефакты CI | [GitHub runner-images](https://github.com/actions/runner-images), [upload-artifact](https://github.com/actions/upload-artifact) | Зафиксировать toolchain и зависимости. Windows-job собирает EXE и запускает дымовой тест, артефакт доступен для отдельной проверки совместимости |
| Сценарии PR и их отчёт | [GitHub Spec Kit](https://github.com/github/spec-kit), [Keploy](https://github.com/keploy/keploy) | Spec Kit — пример рабочего процесса вокруг требований. Keploy — пример повторного исполнения и отображения разницы. Для языка нужен собственный тестовый формат с идентификаторами сценариев, базовым SHA и статусом непроверенного сценария |
| Аудиопрототип | [CPAL](https://github.com/RustAudio/cpal), [Hound](https://github.com/ruuda/hound) | CPAL — кандидат на адаптер ввода, Hound — на чтение и запись WAV. Проверить выбор устройства и формат на Windows 10. Обработку уровней тестировать на синтетических отсчётах, обработку отказов — на подменяемых адаптерах |
| Устойчивость к случайным входам | [Proptest](https://github.com/proptest-rs/proptest), [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) | Проверять свойства лексера и форматтера. Например, повторное форматирование даёт тот же результат. Fuzz-проверки подключить отдельно после появления устойчивого входного API компилятора |
| CLI | [Clap](https://github.com/clap-rs/clap) | Кандидат для разбора аргументов. Сначала определить интерфейс `build`, `run`, `check` и правила вывода ошибок и кодов завершения |
| Редактор после первого EXE | [Rowan](https://github.com/rust-analyzer/rowan), [rust-analyzer](https://github.com/rust-lang/rust-analyzer), [Tree-sitter](https://github.com/tree-sitter/tree-sitter), [LSP](https://github.com/microsoft/language-server-protocol) | Первые функции редактора — диагностика и переход к определению по данным компилятора. Rowan — вариант хранения дерева с исходным текстом. Tree-sitter рассматривать, если нужна независимая подсветка при редактировании неполного файла |

</details>


Порядок работ для первой реализации:

1. Зафиксировать минимальную грамматику с корректными и ошибочными программами. Сразу проверить полные и короткие формы и правила отступов.
2. Собрать минимальный EXE и проверить вывод и код завершения. Это проверит границу между компилятором, линковщиком и Windows до разработки библиотек.
3. Закрепить диагностику и CLI тестами. Первый двуверсионный сценарий можно сделать на обычной функции с одинаковым входом. Файлы, подмена устройства и интеграция с PR расширят этот сценарий после появления ввода-вывода, как описано в разделе 8.

Сторонние зависимости выбираем по результатам небольших прототипов. При сравнении смотрим на лицензию, поддержку нужной версии Rust, целевые платформы и стоимость обновления. На первом этапе особую ценность имеют диагностика и проверенный маршрут до EXE. Парсер редактора и интеграции с публикацией релизов можно оценить после него.

### Дополнительные референсы совместимости

<details>
<summary>Развернуть таблицу · Дополнительные референсы совместимости (14 строк)</summary>

| Язык / платформа | Документация и исходники | Что проверяем |
| --- | --- | --- |
| C# / .NET | [Native AOT](https://learn.microsoft.com/en-us/dotnet/core/deploying/native-aot/interop) · [P/Invoke](https://learn.microsoft.com/en-us/dotnet/standard/native-interop/pinvoke) · [runtime](https://github.com/dotnet/runtime) | Двусторонний C ABI, структуры, владение |
| Go | [cgo](https://pkg.go.dev/cmd/cgo) | C-совместимый экспорт и буферы |
| Java / Kotlin | [JNI](https://docs.oracle.com/en/java/javase/21/docs/specs/jni/index.html) · [Kotlin C interop](https://kotlinlang.org/docs/native-c-interop.html) · [Kotlin](https://github.com/JetBrains/kotlin) | JVM/JAR, ссылки, исключения, нативные обёртки |
| Python | [Embedding CPython](https://docs.python.org/3/extending/embedding.html) · [C API](https://docs.python.org/3/c-api/index.html) | Встраивание, управление ссылками, GIL и ошибки |
| JavaScript / TypeScript | [Node-API](https://nodejs.org/api/n-api.html) · [Node.js addons](https://nodejs.org/api/addons.html) · [TypeScript](https://github.com/microsoft/TypeScript) | IPC, нативные модули, TS через JS |
| Lua | [Справочник 5.4](https://www.lua.org/manual/5.4/) · [исходники](https://www.lua.org/source/) | Встраиваемая VM, стек и обработка ошибок |
| Fortran | [C interoperability](https://gcc.gnu.org/onlinedocs/gfortran/Interoperability-with-C.html) | Числовые массивы и соглашения вызовов |
| Ruby | [C extensions](https://docs.ruby-lang.org/en/master/extension_rdoc.html) · [исходники](https://github.com/ruby/ruby) | Опциональный адаптер, строки и исключения |
| PHP | [FFI](https://www.php.net/manual/en/book.ffi.php) · [исходники](https://github.com/php/php-src) | Вызовы экспортов и IPC |
| Dart | [C interop](https://dart.dev/interop/c-interop) | Нативная библиотека и правила памяти |
| Swift | [Документация](https://www.swift.org/documentation/) | C-совместимые обёртки |
| Assembly | [Windows x64 ABI](https://learn.microsoft.com/en-us/cpp/build/x64-calling-convention) · [System V x86-64 ABI](https://gitlab.com/x86-psABIs/x86-64-ABI) | Регистры, стек, выравнивание, объектные файлы |
| WebAssembly | [Спецификация](https://webassembly.github.io/spec/) · [WASI](https://wasi.dev/) · [Component Model](https://component-model.bytecodealliance.org/) | Изоляция, интерфейсы компонентов, будущая цель компиляции |
| HTML / CSS | [HTML](https://html.spec.whatwg.org/) · [CSS](https://www.w3.org/Style/CSS/) | Декларативные интерфейсы, не нативный FFI |

</details>


### Реальные библиотеки для практических тестов

<details>
<summary>Развернуть таблицу · Реальные библиотеки для практических тестов (11 строк)</summary>

| Библиотека | Источник | Сценарий |
| --- | --- | --- |
| SQLite | [C API](https://www.sqlite.org/c3ref/intro.html) | Запросы, строки, ошибки, закрытие |
| zlib | [Manual](https://zlib.net/manual.html) | Буферы, сжатие и восстановление |
| libcurl | [C API](https://curl.se/libcurl/c/) | HTTP на локальном сервере, callbacks |
| SDL3 | [Wiki](https://wiki.libsdl.org/SDL3/FrontPage) | Окна, события, устройства |
| NumPy | [C API](https://numpy.org/doc/stable/reference/c-api/) | Массивы, dtype, форма, владение |
| OpenCV | [Документация](https://docs.opencv.org/) | Изображения через C-обёртку |
| ONNX Runtime | [C API](https://onnxruntime.ai/docs/api/c/) | Тензоры, модели, CPU/GPU |
| Java Collections | [Java 21 API](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/package-summary.html) | Объекты и списки |
| Gson | [Репозиторий](https://github.com/google/gson) | Сторонний JAR и JSON |
| Windows API | [Win32 API](https://learn.microsoft.com/en-us/windows/win32/api/) · [WASAPI](https://learn.microsoft.com/en-us/windows/win32/coreaudio/wasapi) | Файлы, устройства, звук |
| Lua | [C API](https://www.lua.org/manual/5.4/manual.html#4) | Скрипт, ошибка, освобождение VM |

</details>


### Приоритеты изучения

- Сейчас: CPython, Go, Rust, Cranelift, C/C++, Zig и D — фронтенд, типы, диагностика, ABI и сборка.
- При проектировании памяти: Austral, Vale, ATS, Swift, Iron, Koka, Jif, Flow Caml; не переносить полные модели без проверки удобства.
- Для адаптеров: Valen, Mojo, Julia, .NET, JNI, Node-API, Lua, Fortran и остальные референсы матрицы.
- Для тестов и проверки поведения: P, Dafny, Roc, Gleam, Unison, Troupe, Esterel, Nushell, Wren, Epigram, Beluga, EnerJ и Quipper. Экспериментальные идеи исследовать только при наличии конкретного сценария.
- Dart, Slang, Cera, HTML/CSS, WebAssembly и редакторские инструменты — дополнительные источники решений, не обязательные зависимости.

Полные сравнительные таблицы достоинств и компромиссов, исследования Developer Experience за 2017–2026 годы, первоисточники и критерии PR остаются в [полной спецификации](docs/language-core-plan.md), разделы 1, 6–10. Каталог собран из текущего плана и аудита; наличие ссылки не означает внедрения или проверки всех версий внешнего проекта.

---

## Полный архитектурный аудит и план развития Niron 0.1.0

Аудит сопоставляет актуальное состояние [репозитория Niron](https://github.com/LuwnFM/Niron/tree/main), исходники компилятора, тесты, README и наш [полный план разработки](https://github.com/LuwnFM/Niron/blob/main/docs/language-core-plan.md).

**Сейчас у нас рабочий фундамент нативного языка программирования, но далеко не весь запланированный язык.** Мы уже доказали, что можем выпускать самостоятельные программы под Windows, проверять их семантику и взаимодействовать с другими языками. Теперь важно расширять возможности ядра так, чтобы через несколько версий не пришлось полностью переписывать компилятор.

Я бы ориентировался на следующую комбинацию:

- Простота написания кода — Python.
- Производительность и нативная компиляция — Rust, C, D.
- Удобство сборки и инструментов — Go.
- Управление ресурсами — Rust, Austral, D.
- Межъязыковая совместимость — C, Zig, Julia, Mojo.
- Проверка поведения программ, включая написанные ИИ, — P, Dafny, Unison.

При этом не стоит переносить в Niron все особенности этих языков. Наша задача — объединить полезные свойства без накопления лишнего синтаксиса и зависимостей.

### 1. Какие ещё языки необходимо поддерживать

Совместимость лучше строить не отдельно под каждый язык, а через несколько универсальных интерфейсов. Это позволит поддерживать десятки языков без десятков отдельных реализаций внутри компилятора.

Предлагаемая архитектура межъязыковой совместимости. Не все эти интерфейсы реализованы сейчас.

```mermaid
flowchart LR
    N[Niron] --> C[C ABI: C, C++, Rust, D, Zig, Go]
    N --> R[Runtime API: Python, JVM, .NET, Lua]
    N --> I[IPC / RPC: JavaScript и другие языки]
    N --> W[WebAssembly: изолированные модули]
```

#### Приоритет совместимости

<details>
<summary>Развернуть таблицу · Приоритет совместимости (21 строк)</summary>

| Язык        | Способ интеграции                         | Приоритет     |
| ----------- | ----------------------------------------- | ------------- |
| C           | Прямой C ABI                              | Обязательный  |
| C++         | Обёртки C ABI                             | Обязательный  |
| Rust        | `extern "C"`, DLL, статические библиотеки | Обязательный  |
| Python      | CPython API и процессы                    | Обязательный  |
| Java        | JNI и процессы                            | Высокий       |
| C# / .NET   | Native AOT, P/Invoke                      | Высокий       |
| JavaScript  | Node.js, процессы или встраиваемый движок | Высокий       |
| TypeScript  | Через скомпилированный JavaScript         | Высокий       |
| Go          | C ABI, процессы                           | Высокий       |
| Zig         | C ABI                                     | Высокий       |
| D           | C ABI                                     | Высокий       |
| Lua         | Встраиваемый интерпретатор                | Средний       |
| Julia       | C API, численные библиотеки               | Средний       |
| Fortran     | `ISO_C_BINDING`                           | Средний       |
| Kotlin      | JVM или Kotlin/Native                     | Средний       |
| Swift       | C-совместимые интерфейсы                  | Средний       |
| Ruby        | Runtime API, процессы                     | Низкий        |
| PHP         | Runtime API, процессы                     | Низкий        |
| Dart        | FFI, процессы                             | Низкий        |
| Assembly    | Объектные файлы и ABI                     | Высокий       |
| WebAssembly | Отдельная среда исполнения                | Перспективный |

</details>


Rust не гарантирует стабильность собственного ABI, поэтому даже в случае Rust разумнее использовать стандартизованную границу C ABI. Аналогично для C++ предпочтительны C-совместимые обёртки.

Для C# компиляция Native AOT позволяет экспортировать функции как нативные точки входа C. Это особенно полезно для будущей интеграции с игровыми и настольными приложениями.

HTML и CSS тоже пригодятся в будущем для интерфейсов приложений, однако это не отдельные языки для нативных вызовов функций.

### 2. Насколько глубоко сейчас работает совместимость

Исходные 22 успешные проверки Windows-комплекта — это хорошие дымовые тесты, но не полноценная проверка всех вариантов взаимодействия.

<details>
<summary>Развернуть таблицу · 2. Насколько глубоко сейчас работает совместимость (19 строк)</summary>

| Возможность                                     | Текущий статус                        |
| ----------------------------------------------- | ------------------------------------- |
| Вызов внешней функции из Niron                  | Работает                              |
| Передача целых 64-битных чисел                  | Работает                              |
| Подключение DLL                                 | Работает                              |
| Подключение статических библиотек               | Поддерживается, нужны отдельные тесты |
| Вызов Python отдельным процессом                | Работает                              |
| Вызов Java отдельным процессом                  | Работает                              |
| Прямое встраивание Python                       | Нет                                   |
| Прямой вызов Java через JVM                     | Нет                                   |
| Импорт сторонних Python-пакетов через API Niron | Нет                                   |
| Импорт JAR                                      | Нет                                   |
| Вызов Niron из других языков                    | Нет                                   |
| Передача дробных чисел                          | Нет                                   |
| Передача строк через FFI                        | Нет                                   |
| Передача массивов и структур                    | Нет                                   |
| Передача указателей                             | Нет                                   |
| Обратные вызовы (callbacks)                     | Нет                                   |
| Безопасное освобождение внешней памяти          | Нет                                   |
| Генерация DLL из Niron                          | Нет                                   |
| Автоматическая генерация обёрток                | Нет                                   |

</details>


Особенно важно сделать совместимость **двусторонней**. Чтобы не только Niron использовал библиотеки Python, C++ и Rust, но и программы на этих языках могли подключать библиотеки, написанные на Niron.

#### Как улучшить уже существующие интеграции

**Python.** Добавить необязательное встраивание CPython, позволяющее загружать NumPy, библиотеки машинного обучения и обработки звука без запуска нового процесса на каждый вызов. Официальный Python C API предусматривает такое встраивание.

**Java.** Добавить запуск JVM внутри приложения через JNI Invocation API, импорт JAR и взаимодействие с объектами. Это позволит перейти от простого запуска Java-программы к вызовам конкретных методов.

**Rust.** Расширить поддержку C ABI до буферов, структур, чисел разных размеров и функций обратного вызова.

**C и C++.** Проверить подключение настоящих библиотек, а не только демонстрационных функций.

#### Какие реальные библиотеки стоит проверять

<details>
<summary>Развернуть таблицу · Какие реальные библиотеки стоит проверять (11 строк)</summary>

| Библиотека       | Что проверяем                           |
| ---------------- | --------------------------------------- |
| SQLite           | Базы данных, строки, указатели, ресурсы |
| zlib             | Сжатие и передачу буферов               |
| libcurl          | Сеть, HTTP, callbacks                   |
| SDL3             | Окна, события, устройства               |
| NumPy            | Массивы и численные операции            |
| OpenCV           | Изображения и сложные структуры         |
| ONNX Runtime     | Машинное обучение и тензоры             |
| Java Collections | Объекты, списки и строки                |
| Java Gson        | JSON и сторонние JAR                    |
| Windows API      | Прямое взаимодействие с ОС              |
| Lua              | Встраивание другого языка               |

</details>


Я бы начал с SQLite. Его C-интерфейс позволяет в одном прикладном сценарии проверить передачу данных, подготовку запросов, обработку ошибок и освобождение ресурсов.

Все эти библиотеки следует подключать опционально. Базовый Niron должен по-прежнему работать без их установки.

### 3. Что из нашего плана уже реализовано

Сверка с этапами из документации, а не приблизительная оценка по количеству написанного кода.

#### 0

**Грамматика и примеры**

Основы реализованы

#### 1

**Первый самостоятельный EXE**

Работает на Windows 10

#### 2

**Ядро и инструменты**

Частично реализовано

#### 3

**Ресурсы, модули и файлы**

Не реализовано

#### 4

**Микрофон и WAV**

Не реализовано

#### 5

**Бот и проверка поведения**

Не реализовано

#### 6

**Платформы и библиотеки**

Частично реализовано

Два этапа закрыты на уровне прототипа, два частично реализованы, три ещё не начаты. Дополнительно остаётся проверка на полностью чистой Windows.

#### Подробная проверка требований

<details>
<summary>Развернуть таблицу · Подробная проверка требований (38 строк)</summary>

| Требование первоначального плана      | Состояние                                      |
| ------------------------------------- | ---------------------------------------------- |
| Расширения `.niron` и `.nrn`          | Реализовано                                    |
| Нативный EXE                          | Реализовано                                    |
| Windows 10 x64                        | Проверено                                      |
| Linux x64                             | Реализовано                                    |
| Полные и короткие ключевые слова      | Реализовано частично                           |
| `function / fn`                       | Реализовано                                    |
| `print / prnt`                        | Реализовано                                    |
| `variable / var`                      | Реализовано                                    |
| `microphone / mic`                    | Нет                                            |
| `length / len` | Реализовано: Text, Buffer, IntList |
| Синтаксис без фигурных скобок         | Реализовано                                    |
| Вложенность через отступы             | Реализовано                                    |
| Автоматический вывод локальных типов  | Реализовано                                    |
| Статическая типизация                 | Реализовано                                    |
| Целочисленная арифметика              | Реализовано                                    |
| Проверка переполнения                 | Реализовано                                    |
| Функции и параметры                   | Реализовано                                    |
| Условия и циклы                       | Реализовано                                    |
| Неизменяемые переменные               | Реализовано                                    |
| Текст UTF-8 | Динамический неизменяемый Text, конкатенация |
| Модули и импорты | Экспериментальные файловые импорты и алиасы |
| Владение ресурсами | Перемещения Buffer и IntList |
| Заимствование ресурсов | Исключительное на время вызова для Buffer и IntList |
| Автоматическое освобождение ресурсов | Реализовано для Buffer, IntList и Text |
| Типизированные ошибки | FileStatus; общие Result/Option запланированы |
| Отдельное промежуточное представление | Частично: типизированное дерево и Cranelift IR |
| JSON-диагностика                      | Реализовано                                    |
| Форматтер                             | Реализовано                                    |
| Справка по сокращениям                | Частично                                       |
| `niron test` | Реализовано для именованных тестов |
| `check --against`                     | Нет                                            |
| Подмена внешних ресурсов в тестах     | Нет                                            |
| Файлы и стандартная библиотека | Бинарный ввод-вывод; расширение библиотеки запланировано |
| Микрофон и WAV                        | Нет                                            |
| Бот с расписанием                     | Нет                                            |
| Измерения производительности          | Нет                                            |
| Поиск определения символа             | Нет                                            |
| Интеграция с редакторами              | Нет                                            |

</details>


Все академические и экспериментальные идеи из плана — Dafny, P, Koka, Jif, ATS, Unison и другие — пока преимущественно остаются референсами. Их наличие в документации не означает, что соответствующие возможности уже перенесены в Niron.

### 4. Как углубить архитектуру компилятора

Сейчас компилятор имеет достаточно простое устройство. Для первой версии это правильно, но при добавлении модулей, управления памятью и сложных типов текущие компоненты начнут сильно разрастаться.

#### Текущая архитектура

```mermaid
flowchart TD
    S[Исходник] --> P[syntax.rs: lexer, parser, AST] --> H[semantics.rs: типизированное дерево] --> C[codegen.rs: Cranelift] --> L[Линковка]
    R[Runtime C] --> L --> X[EXE / ELF]
```

Исходный код Niron

**syntax.rs**

Лексер, парсер и AST

**semantics.rs**

Имена, типы и типизированное дерево

**codegen.rs**

Cranelift IR и машинный код

Линковщик

Рантайм C

**Нативный EXE / ELF**

Я обнаружил несколько ограничений текущей реализации, которые нормальны для прототипа, но требуют внимания до дальнейшего масштабирования.

<details>
<summary>Развернуть таблицу · Текущая архитектура (9 строк)</summary>

| Компонент            | Ограничение                                                                                          |
| -------------------- | ---------------------------------------------------------------------------------------------------- |
| Система типов        | Только три основных типа                                                                             |
| Генератор кода       | `Integer` — `I64`, `Boolean` — `I8`, `Text` и `Buffer` — нативные указатели                                            |
| Семантический анализ | Возвращает первую найденную ошибку вместо набора ошибок                                              |
| Диагностика          | Координаты рассчитаны на простой однофайловый исходник                                               |
| CLI                  | Принимает ровно один исходный файл                                                                   |
| Внешние функции      | Только целочисленные параметры и целый либо отсутствующий результат                                  |
| Рантайм              | Минимальная реализация на C                                                                          |
| Python/Java-адаптер  | Ошибка представлена специальным значением `i64::MIN`, которое может совпасть с корректным числом     |
| Тестирование         | В исходном аудите: восемь интеграционных тестовых функций Rust и 22 проверки; поддержка запуска добавила девятый тест и ещё три проверки комплекта |

</details>


#### Предлагаемая архитектура

```mermaid
flowchart TD
    S[Исходники проекта] --> F[Frontend: lexer, parser, AST, imports, types]
    F --> H[HIR] --> M[MIR: control flow, ownership, errors, optimization]
    M --> B[Backend: Cranelift] --> L[Линковка] --> X[Windows / Linux]
    M -. будущий бэкенд .-> W[Wasm]
    R[Runtime, stdlib, FFI] --> L
    D[Диагностика, CLI, LSP, тесты] --- F
```

**Исходники проекта**

.niron / .nrn

Frontend — анализ языка

Лексер

Парсер

AST

Модули и импорты

Разрешение имён

Проверка типов

Middle-end — семантика программы

HIR — типизированное представление

MIR — операции и потоки управления

Владение ресурсами

Проверка памяти

Обработка ошибок

Оптимизация

Backend — генерация кода

Cranelift

Другие бэкенды\*

Объектные файлы и линковка

Windows

Linux

Wasm\*

Общие компоненты

Стандартная библиотека

Runtime

FFI и адаптеры

Диагностика

Тестирование

CLI / LSP

\* Дополнительные бэкенды и WebAssembly — перспективные возможности, не обязательные для ближайшей версии.

Самое полезное архитектурное изменение — отделение семантики Niron от конкретного генератора машинного кода.

Rust использует отдельное промежуточное представление MIR для анализа потоков данных и преобразования программы. Нам пригодится аналогичная идея, но значительно более простая реализация.

Текущее типизированное дерево можно развить в HIR, не переписывая его с нуля. MIR добавить тогда, когда начнётся реализация владения ресурсами.

#### Предлагаемая структура репозитория

```
Niron/
├── compiler/
│   ├── frontend/
│   │   ├── lexer/
│   │   ├── parser/
│   │   └── ast/
│   ├── semantics/
│   │   ├── types/
│   │   ├── symbols/
│   │   └── ownership/
│   ├── ir/
│   ├── backend/
│   ├── diagnostics/
│   └── driver/
├── runtime/
│   ├── memory/
│   ├── platform/
│   └── ffi/
├── stdlib/
├── interop/
│   ├── c/
│   ├── python/
│   ├── java/
│   └── dotnet/
├── tools/
│   ├── cli/
│   ├── formatter/
│   └── test_runner/
├── tests/
├── benchmarks/
├── examples/
├── scripts/
└── docs/
```

Это целевая структура. Не стоит сейчас создавать десятки пустых папок или превращать каждый компонент в отдельный пакет. Разделять их следует по мере появления реальной ответственности.

### 5. Всё ли мы достаточно упростили?

Синтаксис уже достаточно компактный. Но удобство языка определяется не только количеством символов, а также количеством правил, которые нужно запомнить, простотой установки и понятностью ошибок.

#### Сравнение синтаксиса

**Niron — текущий рабочий синтаксис**

```
function add(a Integer, b Integer) returns Integer
    return a + b

fn main
    print(add(20, 22))
```

**Python**

```
def add(a: int, b: int) -> int:
    return a + b

print(add(20, 22))
```

**Rust**

```
fn add(a: i64, b: i64) -> i64 {
    a + b
}

fn main() {
    println!("{}", add(20, 22));
}
```

Niron уже избавился от обязательных фигурных скобок, точек с запятой, макроса печати и отдельного символа для указания возвращаемого типа.

Однако Python в этом примере всё равно короче. Нам не обязательно побеждать Python по количеству символов: главное — сохранить статические гарантии и удобство чтения.

#### Что необходимо дополнительно упростить

<details>
<summary>Развернуть таблицу · Что необходимо дополнительно упростить (11 строк)</summary>

| Область                 | Предлагаемое решение                          |
| ----------------------- | --------------------------------------------- |
| Типизация               | Автоматический вывод там, где он однозначен   |
| Импорты                 | Одинаковые правила для модулей и библиотек    |
| Работа с памятью        | Автоматическая очистка по умолчанию           |
| Ошибки                  | Короткая, но явная обработка                  |
| Зависимости             | Один манифест проекта                         |
| Компиляция              | Одна команда без ручной линковки              |
| Тестирование            | Встроенная команда `niron test`               |
| Профилирование          | Единый инструмент измерений                   |
| Документация            | Автоматическая генерация из исходников        |
| Полные и короткие формы | Единое значение, без дублирования реализации  |
| FFI                     | Генерация обёрток вместо ручной настройки ABI |

</details>


Например, в будущем использование файла могло бы выглядеть так:

```
import filesystem as fs

fn main
    let content = fs.read_text("notes.txt")
    print(content)
```

А вызов Python-библиотеки — примерно так:

```
import python.numpy as np

fn main
    let values = np.array([1, 2, 3])
    print(np.mean(values))
```

Это **предложения по будущему синтаксису**, а не уже работающий код. Перед утверждением необходимо определить, как обрабатываются ошибки, зависимости и владение полученными данными.

### 6. Что добавить в сам язык

<details>
<summary>Развернуть таблицу · 6. Что добавить в сам язык (26 строк)</summary>

| Возможность                    | Приоритет                     |
| ------------------------------ | ----------------------------- |
| Динамические строки            | Критический                   |
| Массивы и списки               | Критический                   |
| Байтовые буферы                | Критический                   |
| Модули                         | Критический                   |
| `Float32`, `Float64`           | Критический                   |
| Целые числа разных размеров    | Высокий                       |
| Структуры                      | Высокий                       |
| Перечисления                   | Высокий                       |
| Словари                        | Высокий                       |
| `for`, `break`, `continue`     | Высокий                       |
| Логические операторы           | Высокий                       |
| `Option` — отсутствие значения | Высокий                       |
| `Result` — обработка ошибок    | Высокий                       |
| Владение и заимствование       | Высокий                       |
| Обобщённые типы (generics)     | Высокий                       |
| Интерфейсы                     | Высокий                       |
| Сопоставление с образцом       | Средний                       |
| Замыкания                      | Средний                       |
| Многопоточность                | Средний                       |
| Async/await                    | Средний                       |
| Вычисления при компиляции      | Позднее                       |
| SIMD                           | Позднее                       |
| GPU-вычисления                 | Позднее                       |
| Макросы                        | Требует отдельного обсуждения |
| Наследование классов           | Необязательно                 |
| Сборщик мусора                 | Необязателен                  |

</details>


Я бы не стал сразу переносить сложную систему времён жизни Rust, множественное наследование C++ или масштабную объектную модель Java. Их полезные свойства можно получить более простыми средствами: структурами, композицией, интерфейсами и ограниченными заимствованиями.

### 7. Независимость Niron

Здесь необходимо различать четыре уровня.

| Уровень                                                       | Состояние                          |
| ------------------------------------------------------------- | ---------------------------------- |
| Запуск готовых приложений без Rust, Python и Zig              | Реализовано для обычных приложений |
| Компиляция Niron без установки сторонних компиляторов         | Реализовано в Windows-комплекте    |
| Собственная реализация линковщика и генератора машинного кода | Нет                                |
| Компилятор, написанный на самом Niron                         | Нет                                |

В перспективе можно сделать собственный компилятор на Niron, но для этого не обязательно отказываться от Cranelift или писать собственный линковщик.

Самостоятельность языка не требует заново создавать абсолютно все технические компоненты. Важнее контролировать спецификацию, стандартную библиотеку, поставку, совместимость и возможность воспроизвести сборку.

### 8. Что дополнительно проверять

Нам нужно постепенно превратить `Niron-Check.cmd` из базового диагностического инструмента в полноценный набор проверок совместимости.

#### План расширенного тестирования

Все 30 пунктов выбраны для будущей проверки.

**Компилятор**
- [ ] Все команды CLI
- [ ] Корректные и ошибочные программы
- [ ] Повторяемость форматирования
- [ ] Случайные и повреждённые исходники
- [ ] Сборка нескольких файлов

**Межъязыковые вызовы**
- [ ] C и C++
- [ ] Rust, Go, Zig и D
- [ ] Python и Java
- [ ] C# / .NET
- [ ] JavaScript / Node.js
- [ ] Обратные вызовы и экспорт функций
- [ ] Строки, структуры и буферы

**Память и надёжность**
- [ ] Утечки памяти
- [ ] Границы массивов
- [ ] Двойное освобождение
- [ ] Использование после освобождения
- [ ] Ошибки внешних библиотек
- [ ] Восстановление после отказа

**Платформа**
- [ ] Работа без интернета
- [ ] Windows 10 и 11
- [ ] Linux x64
- [ ] Пути с пробелами и кириллицей
- [ ] Работа без прав администратора
- [ ] Полностью чистая установка ОС

**Производительность**
- [ ] Время компиляции
- [ ] Время запуска
- [ ] Размер EXE
- [ ] Использование RAM
- [ ] Нагрузка на CPU
- [ ] Задержка внешних вызовов

Это список будущих проверок. Отметки показывают выбранные задачи, а не результаты их выполнения.

Все сторонние компиляторы и среды, необходимые для тестирования новых интеграций, можно устанавливать в CI. На твоём компьютере по-прежнему должен оставаться один проверочный CMD, который использует готовые тестовые библиотеки.

### 9. Предлагаемый план следующих версий

**0.1**

**Рабочий фундамент**

Текущая версия

Компилятор, EXE, базовые типы, диагностика, первые внешние вызовы.

**0.2**

**Расширение ядра**\
Модули, динамические строки, числа, коллекции, улучшенная архитектура и `niron test`.

**0.3**

**Безопасность ресурсов и FFI**\
Владение памятью, структуры, указатели, `Result`, `Option`, файловые операции, импорт и экспорт нативных библиотек.

**0.4**

**Межъязыковая экосистема**\
Python, Java, C#, JavaScript, дополнительные нативные языки, автоматизация обёрток.

**0.5**

**Практическое применение**\
Микрофон, WAV, обработка звука, сеть, SQLite, JSON, боты и расписания.

**0.6**

**Отличительные возможности**\
Сравнение поведения двух версий программы, детерминированные тесты, подмена ресурсов, проверка изменений ИИ.

**0.7–0.9**

**Подготовка к стабильному языку**\
Оптимизация, редакторы, менеджер пакетов, документация, стабильный ABI, дополнительные платформы.

**1.0**

**Стабильный Niron**\
Зафиксированная спецификация, полноценное тестирование, стабильная стандартная библиотека и правила обратной совместимости.

Номера версий предложены мной и пока не утверждены.

### 10. Что будет отличать Niron от остальных языков

Я бы выделил шесть основных направлений, которые стоит сохранять при любом дальнейшем расширении:

- **Human-friendly** — читаемый синтаксис без избыточных конструкций.
- **AI-friendly** — однозначная семантика и машиночитаемые ошибки.
- **Interop-first** — совместимость с существующими библиотеками.
- **Standalone** — самостоятельная сборка и поставка программ.
- **Behavior-first** — встроенная проверка изменений поведения программы.
- **Native-first** — нативная производительность с возможностью её измерения.

Особенно перспективно пятое направление. Вместо того чтобы просто облегчать написание кода ИИ, мы можем облегчить проверку того, что ИИ ничего не сломал. Эта идея уже присутствует в нашем первоначальном плане.

**Мой вывод:** пока не нужно переписывать Niron с нуля или менять Rust и Cranelift. Нужно комплексно расширять существующее ядро, сохраняя проверенный фундамент 0.1.0, параллельно улучшая архитектуру и тестирование.

Аудит зафиксирован в README. Новые архитектурные решения, расширения синтаксиса и порядок версий являются планом, а не утверждением о реализованных возможностях; открытые решения спецификации требуют согласования.

#### Дополнительные критерии и источники

- [Rust ABI](https://doc.rust-lang.org/reference/items/external-blocks.html), [C# Native AOT exports](https://learn.microsoft.com/en-us/dotnet/core/deploying/native-aot/interop), [CPython embedding](https://docs.python.org/3/extending/embedding.html), [JNI Invocation API](https://docs.oracle.com/en/java/javase/21/docs/specs/jni/invocation.html), [SQLite C API](https://www.sqlite.org/c3ref/intro.html), [Rust MIR](https://rustc-dev-guide.rust-lang.org/mir/index.html).
- ABI проверять в обе стороны, включая размеры и выравнивание типов, соглашения о вызовах, владение буфером, ошибки без специальных чисел-сентинелов, отказ загрузки и несовместимую версию библиотеки. Внешние исключения не должны пересекать C ABI.
- В 0.2 прежде чем добавлять динамический Text и коллекции, определить минимальные правила владения и очистки, представление значения и поведение при отказе выделения; полноценные заимствования можно развивать в 0.3. Не добавлять динамические типы поверх универсального I64 без согласованного layout.
- Проверять совместимость на настоящих библиотеках и на синтетических ABI-фикстурах; дополнительные runtime не требуются базовому компилятору.



## Референсы оформления документации

Визуальная подача опирается на [awesome-readme](https://github.com/matiassingers/awesome-readme), [Best-README-Template](https://github.com/othneildrew/Best-README-Template), [Vite](https://github.com/vitejs/vite), [Tauri](https://github.com/tauri-apps/tauri), [Supabase](https://github.com/supabase/supabase), [Appwrite](https://github.com/appwrite/appwrite), [Excalidraw](https://github.com/excalidraw/excalidraw), [Raycast Extensions](https://github.com/raycast/extensions) и [Motion](https://github.com/motiondivision/motion). Для дополнительных идей: [awesome-github-profile-readme](https://github.com/abhisheknaiidu/awesome-github-profile-readme), [Awesome-Profile-README-templates](https://github.com/kautukkundan/Awesome-Profile-README-templates), [awesome-README-templates](https://github.com/elangosundar/awesome-README-templates), [standard-readme](https://github.com/RichardLitt/standard-readme), [readme-template](https://github.com/topics/readme-template), [Хабр](https://habr.com/ru/companies/mws/articles/919184/). Niron использует собственный баннер, рабочие ссылки, статус CI и релизов, Mermaid, короткий пример и полную техническую часть. Карточки личной статистики и вымышленные демо не используются.

## Проверки выпуска

Контрольная точка 0.1.2 подготовлена на основе зелёного CI Windows/Linux: по 18 интеграционных тестов на каждой ОС, 27 проверок переносимого комплекта без ошибок и пропусков, проверки адресов, утечек и неопределённого поведения в Linux. [Заметки к выпуску](docs/releases/0.1.2.md). Текущая версия и новые возможности указаны в заметках к выпуску в начале страницы. Доказательство универсальности относится к идеализированной семантике, а не бесконечной физической памяти.
