# Niron licensing / Лицензирование Niron

Public founder and maintainer: **LuwnFM**. This policy applies only to original Niron material that the relevant licensors have the right to license. Third-party material retains its applicable notices and licenses. No claim is made to ownership of third-party code, the programming-language concept or independently created implementations.

| Scope | SPDX identifier | Terms |
| --- | --- | --- |
| Compiler, CLI, build scripts, tests, website implementation and other original project code unless specified below | GPL-3.0-only | [GPLv3](LICENSE) |
| Original runtime code under runtime/ | Apache-2.0 | [Apache license](runtime/LICENSE) |
| Original examples under examples/, including interop bridges | MIT | [MIT license](examples/LICENSE) |
| Original technical prose in README.md, README.ru.md, site/ and docs/ | CC-BY-4.0 | [CC BY 4.0](docs/LICENSE) |
| Future standard library (not yet implemented) | Apache-2.0, planned | Individual files must be identified before release |
| Brand artwork and logos under docs/assets/ and site/assets/ | Reserved to the extent protected and owned | [Brand policy](TRADEMARKS.md) |
| Legal and project-policy texts | Reading and verbatim sharing allowed for informing users; underlying standard licenses keep their own terms | This is not a license grant for other materials |

Specific file notices and third-party license terms take precedence for the materials they cover. Standard license texts are not relicensed. See [COPYRIGHT](COPYRIGHT), [NOTICE](NOTICE), [SPDX mapping](REUSE.toml).

## Applications written in Niron

Using the compiler does not by itself impose GPL on an application's independently authored code. Niron's runtime is licensed separately because it may be compiled into generated programs. Applications can be proprietary, commercial or open source; comply with licenses of the runtime, copied example code and any linked third-party components. No splash screen, advertising credit, royalty, paid activation, revenue threshold or mandatory commercial contact is required merely to use Niron. Redistribution of the compiler or a covered derivative requires compliance with GPLv3, including corresponding source when conveying binaries as applicable. Private modifications do not by themselves require public disclosure.

Optional commercial licenses for rights actually controlled by LuwnFM and voluntary services are described in [COMMERCIAL-LICENSING.md](COMMERCIAL-LICENSING.md). Nothing in that policy restricts existing open-source grants. Contributor authorship and third-party rights are preserved.

[Russian policy explanations / Русские пояснения](docs/policies.ru.md)

## Русское пояснение

Компилятор распространяется по GPL версии 3 без автоматического выбора последующих версий. Рантайм — Apache 2.0; примеры — MIT; оригинальные технические тексты — CC BY 4.0. Будущая стандартная библиотека планируется под Apache 2.0. Название и логотип регулируются отдельно. Никаких обязательных отчислений или рекламного упоминания за обычное использование языка. Пользователи сохраняют права на собственные программы; соблюдение лицензий включённых компонентов обязательно.

Тексты стандартных лицензий применяются непосредственно. Пояснения не изменяют их условия. Политика применяется к этой версии исходников и не заменяет проверку прав на материалы или условия уже совершённых поставок. Тексты лицензий взяты из SPDX License List v3.26.0, без изменения условий; в MIT заполнено уведомление о правообладателе оригинальных примеров.
