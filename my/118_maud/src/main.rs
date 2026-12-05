use maud::{DOCTYPE, Markup, PreEscaped, html};

////////////////////////////////////////////////////////////////////////////////

#[derive(PartialEq)]
enum Princess {
    Celestia,
    Luna,
    // Cadance,
    // TwilightSparkle,
}

////////////////////////////////////////////////////////////////////////////////

fn main() {
    // Подставляемые переменные, которые экранируются автоматически при подстановке
    let name_1 = "Lyra";
    let best_pony = "Pinkie Pie";
    let numbers = [1, 2, 3, 4];
    let secret_message = "test";
    const GITHUB: &str = "https://github.com";
    let name_2 = "rarity";
    let severity = "critical";
    let post = "<p>Pre-escaped</p>";
    let allow_editing = true;
    let cuteness = 95;
    let user_1 = Princess::Celestia;
    let user_2 = Some("Pinkie Pie");
    let names = ["Applejack", "Rarity", "Fluttershy"];

    // Создание форматированного текста
    let markup: Markup = html! {
        // Так можно интегрировать стандартный <!DOCTYPE html> в начале текста
        (DOCTYPE)
        "\n\n"

        // Непосредственно форматирование текста
        p { "Hi, " (name_1) "!" }
        "\n\n"

        // Добавление переноса строки в варианте <br></br>
        br {}
        // Либо можно в варианте <br> с помощью окончания в виде ;
        br;
        "\n\n"

        // Просто какой-то вставляемый текст
        "Test string"
        "\n\n"

        // Заранее предформатированная строка с переносами в тексте
        // и с сохранением отступов в тексте.
        pre {
            r#"
                Rocks, these are my rocks.
                Sediments make me sedimental.
                Smooth and round,
                Asleep in the ground.
                Shades of brown
                And gray.
            "#
        }
        "\n\n"

        // По умолчанию разные HTML теги тут в тексте у нас экранируются,
        // пример такого текста ниже.
        "<script>alert(\"XSS\")</script>\n"
        // Но мы можем вставить строку, где уже заранее готовый HTML,
        // который не надо экранировать никак специально.
        (PreEscaped("<script>alert(\"XSS\")</script>"))  // <script>...
        "\n\n"

        // Так можно добавлять различные теги, оборачивающие какой-то текст
        h1 { "Poem" }
        p {
            strong { "Rock," }
            " you are a rock."
        }
        "\n\n"

        // Таким образом можно добавлять еще разные аттрибуты у тегов
        link rel="stylesheet" href="poetry.css";
        "\n\n"

        // Еще пример аттрибутов у элементов
        article data-index="12345" {
            h1 { "My blog" }
            tag-cloud { "pinkie pie pony cute" }
        }
        "\n\n"

        ul {
            li {
                a href="about:blank" { "Apple Bloom" }
            }
            li class="lower-middle" {
                "Sweetie Belle"
            }
            li dir="rtl" {
                "Scootaloo "
                small { "(also a chicken)" }
            }
        }
        "\n\n"

        form {
            // Таким образом можно указывать просто аттрибуты без значений - "checked"
            input type="checkbox" name="cupcakes" checked;
            // Но есть еще и старый совместимый способ - "checked?"
            // input type="checkbox" name="cupcakes" checked?;
            " "
            label for="cupcakes" { "Do you like cupcakes?" }
        }
        "\n\n"

        // Есть такой способ указания идентификаторов - "#cannon"
        // и сразу пачки классов у элементов - ".big.scary.bright-red"
        input #cannon .big.scary.bright-red type="button" value="Launch Party Cannon";
        // Раньше нужно было обязательно делать префикс в виде пробела перед символом "#":
        // input #pinkie;
        // Такой же вариант работает на версии rust 2018 и выше
        // input#pinkie;
        "\n\n"

        // Еще имена классов и идентификаторов можно указывать в кавычках для
        // случаев, когда они нормально не парсятся. Вроде бы из-за цифр и тд в тексте.
        div."col-sm-2" { "Bootstrap column!" }
        "\n\n"

        // Если у нас не указывается конкретный тип, а сразу класс или id,
        // то тут у нас тогда подразумевается именно div
        #main {
            "Main content!"
            .tip { "Storing food in a refrigerator can make it 20% cooler." }
        }
        "\n\n"

        // Примеры подстановки различных значений в текст
        p { "Hi, " (best_pony) "!" }
        p {
            "I have " (numbers.len()) " numbers, "
            "and the first one is " (numbers[0])
        }
        "\n\n"

        // Есть даже такая вот интересная возможность выполнять какой-то произвольный код.
        // Но данный код обязательно должен возвращать какую-то строку для подстановки в текст.
        p {
            ({
                // let f: Foo = something_convertible_to_foo()?;
                // f.time().format("%H%Mh")
                "Test code"
            })
        }
        "\n\n"

        // Есть еще такая интересная возможность подставлять текст сразу прямо в аттрибуты тегов
        p title=(secret_message) {
            "Nothing to see here, move along."
        }
        "\n\n"

        // Есть такая вот интересная возможность объединять вместе сразу несколько текстов в аттрибутах и тд
        a href={ (GITHUB) "/lambda-fairy/maud" } {
            "Fork me on GitHub"
        }
        "\n\n"

        // Так же можно делать подстановки в именах классов и идентификаторах,
        // даже вместе их объединяя.
        aside #(name_2) {
            p.{ "color-" (severity) } { "This is the worst! Possible! Thing!" }
        }
        "\n\n"

        // Подставляться может на самом деле любой тип, который реализует трейт Render.
        // Так же можно делать подстановки в функции различные уже готовые.
        h1 { "My super duper blog post" }
        (PreEscaped(post))
        "\n\n"

        // С помощью синтаксиса в квадратных скобках мы можем указывать различные
        // условия, которые позволяют добавлять или нет аттрибуты.
        p contenteditable[allow_editing] {
            "Edit me, I "
            em { "dare" }
            " you."
        }
        p.cute[cuteness > 50] { "Squee!" }
        "\n\n"

        // В коде можно указывать отдельные переменные с помощью синтаксиса @.
        // Еще можно делать опциональные аттрибуты только если они имеют значение
        // Some, а если None - аттрибут вообще не будет добавляться.
        p title=[Some("Good password")] { "Correct horse" }
        @let value = Some(42);
        input value=[value];
        @let title: Option<&str> = None;
        p title=[title] { "Battery staple" }
        "\n\n"

        // Так же можно прямо в коде шаблонов дополнительно делать различные условия форматирования
        @if user_1 == Princess::Luna {
            h1 { "Super secret woona to-do list" }
            ul {
                li { "Nuke the Crystal Empire" }
                li { "Kick a puppy" }
                li { "Evil laugh" }
            }
        } @else if user_1 == Princess::Celestia {
            p { "Sister, please stop reading my diary. It's rude." }
        } @else {
            p { "Nothing to see here; move along." }
        }
        "\n\n"

        // Можно так же еще использовать конструкцию if let
        @if let Some(name) = user_2 {
            (name)
        } @else {
            "stranger"
        }
        "\n\n"

        // Можно использовать сразу же циклы для верстки
        @for name in &names {
            li { (name) }
        }
        "\n\n"

        // Так же внутри циклов можно удобно создавать просто переменные различные локальные
        @for name in &names {
            @let first_letter = name.chars().next().unwrap();
            p {
                "The first letter of "
                b { (name) }
                " is "
                b { (first_letter) }
                "."
            }
        }
        "\n\n"

        // Так же само собой нам доступны конструкции match
        @match user_1 {
            Princess::Luna => {
                h1 { "Super secret woona to-do list" }
                ul {
                    li { "Nuke the Crystal Empire" }
                    li { "Kick a puppy" }
                    li { "Evil laugh" }
                }
            },
            Princess::Celestia => {
                p { "Sister, please stop reading my diary. It's rude." }
            },
            // _ => p { "Nothing to see here; move along." }
        }
        "\n\n"
    };

    // Конвертация шаблона в обычную строку для вывода
    println!("{}", markup.into_string());

    // Пример формирования в виде шаблона
    {
        // Встраиваемый блок какой-то
        let greeting_box = html! {
            div { "Greetings, Maud." }
        };

        // Формируем страничку
        let page_markup = full_page_1("Hello!", greeting_box);

        // Конвертация шаблона в обычную строку для вывода
        println!("{}", page_markup.into_string());
    }
}

/// Базовый заголовок для встраивания с кастомным `page_title`.
fn header(page_title: &str) -> Markup {
    html! {
        (DOCTYPE)
        meta charset="utf-8";
        title { (page_title) }
    }
}

/// Шаблонный конец странички
fn footer() -> Markup {
    html! {
        footer {
            a href="rss.atom" { "RSS Feed" }
        }
    }
}

/// Конечная верстка странички сразу из многих кусков.
///
/// Дополнительно принимает `greeting_box` типа `Markup`, а не `&str`.
fn full_page_1(title: &str, greeting_box: Markup) -> Markup {
    html! {
        // Add the header markup to the page
        (header(title))

        // Отдельно заголовок какой-то
        h1 { (title) }

        // Встраиваемая другая верстка
        (greeting_box)

        // Конец странички
        (footer())
    }
}
