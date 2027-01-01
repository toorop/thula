//! Black ink, white paper, and one green in three tones. No round corner. What is
//! chosen is never shown by its colour alone.

use iced::advanced::{Layout, Renderer as _, Widget, layout, mouse, renderer, widget::Tree};
use iced::font::{Family, Stretch, Weight};
use iced::theme::Palette;
use iced::widget::scrollable::{self as scroll_bar, Scrollbar};
use iced::widget::{Column, TextInput, column, container, row, scrollable, text, text_input};
use iced::{Border, Color, Element, Fill, Font, Length, Rectangle, Size, Theme, color, widget};

pub const MARGIN: f32 = 20.0;
const INK: Color = color!(0x000000);
const PAPER: Color = color!(0xF9FDFA);
/// Behind the panels, and what is chosen.
const FIELD: Color = color!(0xA9E6BD);
/// Under the mouse.
const MID: Color = color!(0xD1F2DB);

/// The files of the font: those below, and nothing else, can be used.
pub const FONTS: [&[u8]; 3] = [
    include_bytes!("../fonts/Archivo-Regular.ttf"),
    include_bytes!("../fonts/Archivo-Bold.ttf"),
    include_bytes!("../fonts/Archivo-SemiExpandedBold.ttf"),
];
pub const FONT: Font = Font {
    family: Family::Name("Archivo"),
    ..Font::DEFAULT
};
pub const BOLD: Font = Font {
    weight: Weight::Bold,
    ..FONT
};
const TITLE: Font = Font {
    stretch: Stretch::SemiExpanded,
    ..BOLD
};

pub fn theme() -> Theme {
    let palette = Palette {
        background: FIELD,
        text: INK,
        primary: INK,
        ..Palette::LIGHT
    };
    Theme::custom("Thula", palette)
}

fn line(colour: Color) -> Border {
    Border::default().width(2).color(colour)
}

/// Said of one engine at most, where they are added.
pub const BEST: &str = "Recommended for this computer";

/// To show it. It is written in the logs too.
pub fn reason(e: thula_core::Error) -> String {
    let why = format!("{e:#}");
    thula_core::logs::error(&why);
    why
}

const PAGE: &str = "page";

/// Shows the start of the page.
pub fn to_the_start<Message: 'static>() -> iced::Task<Message> {
    widget::operation::snap_to(PAGE, scrollable::RelativeOffset::START)
}

pub fn to_the_end<Message: 'static>() -> iced::Task<Message> {
    widget::operation::snap_to(PAGE, scrollable::RelativeOffset::END)
}

/// What does not fit in the window, under what always stays visible.
pub fn scroll<'a, Message: 'a>(page: Column<'a, Message>) -> Element<'a, Message> {
    let page = container(page).width(Fill).padding(iced::Padding {
        top: 0.0,
        ..iced::Padding::from(MARGIN)
    });
    // In the margin: the panels are as wide with it as without.
    let bar = Scrollbar::new().width(12).scroller_width(4).margin(4);
    scrollable(page)
        .id(PAGE)
        .height(Fill)
        .direction(scroll_bar::Direction::Vertical(bar))
        .style(bars)
        .into()
}

/// The last line of the window: a heart, which can be clicked, and a few words. It also keeps the
/// rest away from the corners, which Windows and macOS round.
pub fn footer<'a, Message: Clone + 'a>(
    words: impl text::IntoFragment<'a>,
    heart: Message,
) -> Element<'a, Message> {
    const AROUND: f32 = 5.0;
    let heart = widget::button(Mark::Heart)
        .padding(AROUND)
        .on_press(heart)
        .style(|_, status| match status {
            widget::button::Status::Active => widget::button::Style::default(),
            _ => framed(Some(PAPER), INK),
        });
    let words = container(text(words).size(12)).align_right(Fill);
    let line = row![heart, words].align_y(iced::Center);
    // The heart itself is in line with the panels.
    let sides = iced::Padding::from([0.0, MARGIN]).left(MARGIN - AROUND);
    container(line).padding(sides).into()
}

/// What the heart shows, above it.
pub fn gift<'a, Message: Clone + 'a>(by_card: Message, ko_fi: Message) -> Element<'a, Message> {
    let words = column![
        text("Thula is free").size(15).font(BOLD),
        say(
            "One person makes it, in their free time. If it saves you some typing every day, a small donation helps."
        )
    ];
    let line = row![
        words.width(Fill),
        small_button("By card", by_card, true),
        small_button("Ko-fi", ko_fi, false)
    ];
    container(card(line.spacing(8).align_y(iced::Center)))
        .padding(iced::Padding::from([0.0, MARGIN]).top(8).bottom(6))
        .into()
}

fn bars(theme: &Theme, status: scroll_bar::Status) -> scroll_bar::Style {
    let rail = scroll_bar::Rail {
        background: Some(PAPER.into()),
        border: line(INK),
        scroller: scroll_bar::Scroller {
            background: INK.into(),
            border: Border::default(),
        },
    };
    scroll_bar::Style {
        vertical_rail: rail,
        ..scroll_bar::default(theme, status)
    }
}

/// A part of a page, in its frame.
pub fn panel<'a, Message: 'a>(
    title: impl text::IntoFragment<'a>,
    rows: impl IntoIterator<Item = Element<'a, Message>>,
) -> Element<'a, Message> {
    let title = text(title).size(15).font(TITLE);
    card(column![title, column(rows)].spacing(8))
}

/// The same, with a link next to the title.
pub fn panel_with<'a, Message: 'a>(
    title: &'a str,
    link: Element<'a, Message>,
    rows: impl IntoIterator<Item = Element<'a, Message>>,
) -> Element<'a, Message> {
    card(column![titled(title, Some(link)), column(rows)].spacing(8))
}

fn titled<'a, Message: 'a>(
    title: &'a str,
    link: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let title = text(title).size(15).font(TITLE).width(Fill);
    row![title].push(link).align_y(iced::Center).into()
}

/// Texts of several lines, one under the other, with a link next to the title.
pub fn passages<'a, Message: 'a>(
    title: &'a str,
    link: Option<Element<'a, Message>>,
    rows: impl IntoIterator<Item = Element<'a, Message>>,
) -> Element<'a, Message> {
    let mut list = Column::new();
    for (i, passage) in rows.into_iter().enumerate() {
        let line = (i > 0).then(|| {
            widget::rule::horizontal(1).style(|_: &Theme| widget::rule::Style {
                color: INK.scale_alpha(0.3),
                radius: 0.0.into(),
                fill_mode: widget::rule::FillMode::Full,
                snap: true,
            })
        });
        list = list.push(line).push(passage);
    }
    card(column![titled(title, link), list].spacing(8))
}

/// A text of several lines, to click on.
pub fn passage<'a, Message: Clone + 'a>(content: String, click: Message) -> Element<'a, Message> {
    line_of(false, text(content).size(14), click)
}

/// One of several choices, with a mark: a full square for the one in use.
pub fn choice<'a, Message: Clone + 'a>(
    in_use: bool,
    name: String,
    note: Option<String>,
    click: Message,
) -> Element<'a, Message> {
    choice_with(in_use, name, note, None, click)
}

/// The same, with something at the end of the line.
fn choice_with<'a, Message: Clone + 'a>(
    in_use: bool,
    name: String,
    note: Option<String>,
    end: Option<Element<'a, Message>>,
    click: Message,
) -> Element<'a, Message> {
    let mark = if in_use { Mark::Full } else { Mark::Dots };
    let mark = container(mark).padding(iced::Padding::ZERO.top(2));
    let words = container(words(name, note)).width(Fill);
    let line = row![mark, words].push(end.map(|end| container(end).center_y(19)));
    line_of(in_use, line.spacing(10), click)
}

/// A choice that sends the voice to a service: a cloud says so, and more under the mouse.
pub fn online_choice<'a, Message: Clone + 'a>(
    in_use: bool,
    name: String,
    service: &str,
    click: Message,
) -> Element<'a, Message> {
    let content = choice_with(in_use, name, None, Some(Mark::Cloud.into()), click);
    let about = say(format!("Online: your voice is sent to {service}"));
    let about = container(about)
        .padding([5, 9])
        .style(|_| container::Style {
            background: Some(PAPER.into()),
            border: line(INK),
            ..Default::default()
        });
    widget::tooltip(content, about, widget::tooltip::Position::Bottom)
        .delay(std::time::Duration::from_millis(500))
        .into()
}

/// One line of a list, to click on.
pub fn entry<'a, Message: Clone + 'a>(
    open: bool,
    name: String,
    note: Option<String>,
    click: Message,
) -> Element<'a, Message> {
    line_of(open, words(name, note), click)
}

fn words<'a, Message: 'a>(name: String, note: Option<String>) -> Element<'a, Message> {
    let note = note.map(|note| text(note).size(13));
    column![text(name).size(15).font(BOLD)]
        .push(note)
        .spacing(1)
        .into()
}

fn line_of<'a, Message: Clone + 'a>(
    in_use: bool,
    content: impl Into<Element<'a, Message>>,
    click: Message,
) -> Element<'a, Message> {
    use widget::button::{Status, Style};
    widget::button(content)
        .width(Fill)
        .padding([7, 12])
        .on_press(click)
        .style(move |_, status| {
            let fill = match status {
                _ if in_use => Some(FIELD.into()),
                Status::Hovered | Status::Pressed => Some(MID.into()),
                _ => None,
            };
            Style {
                background: fill,
                text_color: INK,
                ..Default::default()
            }
        })
        .into()
}

/// What the lines below have in common, with its picture.
pub fn heading<'a, Message: 'a>(
    mark: Option<Mark>,
    name: &str,
    note: String,
) -> Element<'a, Message> {
    let words = words(name.into(), Some(note));
    let line = row![].push(mark).push(words).spacing(12);
    let line = line.align_y(iced::Center);
    container(line).padding([6, 0]).into()
}

/// Something with what can be done to it at the end of the line.
pub fn item<'a, Message: 'a>(
    selected: bool,
    name: String,
    note: Option<String>,
    actions: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    line_with(selected, words(name, note), actions)
}

/// The same, with something else than words.
pub fn line_with<'a, Message: 'a>(
    selected: bool,
    content: impl Into<Element<'a, Message>>,
    actions: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let content = container(content).width(Fill);
    let line = row![content, actions.into()].spacing(10);
    let line = container(line.align_y(iced::Center)).padding([7, 12]);
    line.style(move |_| container::Style {
        background: selected.then_some(FIELD.into()),
        ..Default::default()
    })
    .into()
}

/// How much of something is done, in full dots, and in words for who wants to know better.
pub fn progress<'a, Message: 'a>(name: String, done: u64, size: u64) -> Element<'a, Message> {
    const DOTS: u64 = 20;
    let percent = (done * 100).checked_div(size).unwrap_or(0).min(100);
    let dots = (0..DOTS).map(|i| {
        let full = i * 100 < percent * DOTS;
        let ink = if full { INK } else { INK.scale_alpha(0.16) };
        let dot = container(widget::space()).width(8).height(8);
        dot.style(move |_| container::Style::default().background(ink))
            .into()
    });
    let dots = row(dots).spacing(3);
    let dots = row![dots, say(format!("{percent}%"))].spacing(8);
    column![text(name).size(15).font(BOLD), dots.align_y(iced::Center)]
        .spacing(1)
        .into()
}

/// A full heart, or only its outline.
pub fn heart<'a, Message: Clone + 'a>(full: bool, click: Message) -> Element<'a, Message> {
    let mark = if full { Mark::Heart } else { Mark::Outline };
    widget::button(mark)
        .padding(6)
        .on_press(click)
        .style(|_, status| match status {
            widget::button::Status::Active => widget::button::Style::default(),
            _ => framed(Some(MID), INK),
        })
        .into()
}

const CLOUD: &[&[u8]] = &[
    b"...###....",
    b"..#...##..",
    b".#......#.",
    b"#........#",
    b"#........#",
    b".########.",
];

const PROCESSOR: &[&[u8]] = &[
    b"..#.#.#.#..",
    b".#########.",
    b"##.......##",
    b".#.......#.",
    b"##..###..##",
    b".#..###..#.",
    b"##..###..##",
    b".#.......#.",
    b"##.......##",
    b".#########.",
    b"..#.#.#.#..",
];

/// With its two fans, and what goes into the computer.
const GRAPHICS: &[&[u8]] = &[
    b"##...............",
    b".################",
    b".#..............#",
    b".#..###...###...#",
    b".#.#...#.#...#..#",
    b".#.#.#.#.#.#.#..#",
    b".#.#...#.#...#..#",
    b".#..###...###...#",
    b".#..............#",
    b".################",
    b".#..#######......",
];

/// A picture made of dots, like the pictures of the site.
#[derive(Clone, Copy)]
pub enum Mark {
    Full,
    /// One dot out of two.
    Dots,
    /// The two diagonals.
    Cross,
    Heart,
    Outline,
    /// Only its outline too: full, it would be heavier than the names.
    Cloud,
    Processor,
    Graphics,
}

impl Mark {
    /// How many dots in width and in height, and their size.
    fn dots(self) -> (u8, u8, f32) {
        match self {
            Mark::Cloud => (10, 6, 2.0),
            Mark::Processor => (11, 11, 2.0),
            Mark::Graphics => (17, 11, 2.0),
            _ => (5, 5, 3.0),
        }
    }

    fn area(self) -> Size {
        let (columns, rows, dot) = self.dots();
        Size::new(f32::from(columns) * dot, f32::from(rows) * dot)
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Mark {
    fn size(&self) -> Size<Length> {
        let Size { width, height } = self.area();
        Size::new(width.into(), height.into())
    }

    fn layout(
        &mut self,
        _: &mut Tree,
        _: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, self.area().width, self.area().height)
    }

    fn draw(
        &self,
        _: &Tree,
        renderer: &mut iced::Renderer,
        _: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let mut fill = |bounds, colour: Color| {
            let quad = renderer::Quad {
                bounds,
                ..Default::default()
            };
            renderer.fill_quad(quad, colour);
        };
        let (columns, rows, dot) = self.dots();
        for i in 0..columns * rows {
            let (x, y) = (i % columns, i / columns);
            let drawn = |rows: &[&[u8]]| rows[usize::from(y)][usize::from(x)] == b'#';
            let colour = match self {
                // In one piece: no line between the dots, whatever the scale of the screen.
                Mark::Full => return fill(bounds, INK),
                Mark::Dots if i % 2 == 0 => INK.scale_alpha(0.6),
                Mark::Cross if x == y || x + y == columns - 1 => INK,
                Mark::Heart if drawn(&[b".#.#.", b"#####", b"#####", b".###.", b"..#.."]) => INK,
                Mark::Outline if drawn(&[b".#.#.", b"#.#.#", b"#...#", b".#.#.", b"..#.."]) => INK,
                Mark::Cloud if drawn(CLOUD) => INK,
                Mark::Processor if drawn(PROCESSOR) => INK,
                Mark::Graphics if drawn(GRAPHICS) => INK,
                _ => continue,
            };
            let corner = iced::Vector::new(f32::from(x), f32::from(y)) * dot;
            let dot = Rectangle::new(bounds.position() + corner, Size::new(dot, dot));
            fill(dot, colour);
        }
    }
}

impl<'a, Message: 'a> From<Mark> for Element<'a, Message> {
    fn from(mark: Mark) -> Self {
        Element::new(mark)
    }
}

/// The top of the window: it has no title bar, and is moved by this one.
pub fn bar<'a, Message: Clone + 'a>(
    tabs: impl Into<Element<'a, Message>>,
    drag: Message,
    close: Message,
) -> Element<'a, Message> {
    let close = widget::button(Mark::Cross)
        .padding(8)
        .on_press(close)
        .style(|_, status| match status {
            widget::button::Status::Active => widget::button::Style::default(),
            _ => framed(Some(PAPER), INK),
        });
    let bar = row![container(tabs).width(Fill), close].align_y(iced::Center);
    widget::mouse_area(container(bar).padding([12.0, MARGIN]))
        .on_press(drag)
        .into()
}

/// The open one is underlined. All are bold, or they would move when one is opened.
pub fn tab<'a, Message: Clone + 'a>(
    open: bool,
    name: &'a str,
    click: Message,
) -> Element<'a, Message> {
    underlined(open, text(name).size(17).font(TITLE), 6, click)
}

/// Shows more, or less, of what is next to it.
pub fn link<'a, Message: Clone + 'a>(
    name: impl text::IntoFragment<'a>,
    click: Message,
) -> Element<'a, Message> {
    underlined(true, text(name).size(13), 3, click)
}

fn underlined<'a, Message: Clone + 'a>(
    open: bool,
    name: text::Text<'a, Theme>,
    padding: u16,
    click: Message,
) -> Element<'a, Message> {
    use widget::button::{Status, Style};
    widget::button(name)
        .padding([padding, 0])
        .on_press(click)
        .style(move |_, status| {
            let under = match status {
                _ if open => INK,
                Status::Hovered | Status::Pressed => INK.scale_alpha(0.35),
                _ => Color::TRANSPARENT,
            };
            // Only the bottom of a gradient: a border would go all around.
            let line = iced::gradient::Linear::new(iced::Radians(std::f32::consts::PI))
                .add_stop(0.0, Color::TRANSPARENT)
                .add_stop(0.89, Color::TRANSPARENT)
                .add_stop(0.9, under)
                .add_stop(1.0, under);
            Style {
                background: Some(iced::Background::Gradient(line.into())),
                text_color: INK,
                ..Default::default()
            }
        })
        .into()
}

/// What the page is for. Cannot be clicked without a message.
pub fn button<'a, Message: Clone + 'a>(
    name: &'a str,
    click: Option<Message>,
) -> Element<'a, Message> {
    push(name.into(), click, true, 15, [8, 14])
}

/// The others.
pub fn quiet_button<'a, Message: Clone + 'a>(
    name: &'a str,
    click: Option<Message>,
) -> Element<'a, Message> {
    push(name.into(), click, false, 15, [8, 14])
}

/// At the end of a line. The main one is full of ink.
pub fn small_button<'a, Message: Clone + 'a>(
    name: impl Into<String>,
    click: Message,
    main: bool,
) -> Element<'a, Message> {
    push(name.into(), Some(click), main, 13, [4, 10])
}

fn push<'a, Message: Clone + 'a>(
    name: String,
    click: Option<Message>,
    main: bool,
    size: u32,
    padding: [u16; 2],
) -> Element<'a, Message> {
    use widget::button::Status;
    widget::button(text(name).size(size).font(BOLD))
        .padding(padding)
        .on_press_maybe(click)
        .style(move |_, status| match status {
            Status::Disabled => framed(None, INK.scale_alpha(0.55)),
            Status::Active if main => widget::button::Style {
                text_color: PAPER,
                ..framed(Some(INK), INK)
            },
            Status::Hovered | Status::Pressed if !main => framed(Some(MID), INK),
            _ => framed(None, INK),
        })
        .into()
}

fn framed(fill: Option<Color>, ink: Color) -> widget::button::Style {
    widget::button::Style {
        background: fill.map(Into::into),
        text_color: ink,
        border: line(ink),
        ..Default::default()
    }
}

pub fn field<'a, Message: Clone + 'a>(
    hint: &str,
    value: &str,
    typed: impl Fn(String) -> Message + 'a,
    enter: Message,
) -> TextInput<'a, Message> {
    text_input(hint, value)
        .size(15)
        .padding([9, 12])
        .on_input(typed)
        .on_submit(enter)
        .style(|_, _| text_input::Style {
            background: Color::TRANSPARENT.into(),
            border: line(INK),
            icon: INK,
            placeholder: INK.scale_alpha(0.65),
            value: INK,
            selection: FIELD,
        })
}

/// What is chosen; a click shows or hides `rows`, all there is to choose from.
/// Not Iced's `pick_list`: in 0.14 its texts are not cut at the edge of the list, and
/// leave a part of themselves behind when they change.
pub fn list<'a, Message: Clone + 'a>(
    shown: &str,
    open: bool,
    click: Message,
    rows: impl IntoIterator<Item = Element<'a, Message>>,
) -> Element<'a, Message> {
    let arrow = text('\u{e800}').font(iced::Font::with_name("Iced-Icons"));
    let shown = text(shown.to_string())
        .size(15)
        .width(Fill)
        .wrapping(text::Wrapping::None);
    let shown = container(shown).width(Fill).clip(true);
    let shown = widget::button(row![shown, arrow.size(15)].spacing(8))
        .width(Fill)
        .padding([9, 12])
        .on_press(click)
        .style(|_, status| match status {
            widget::button::Status::Active => framed(None, INK),
            _ => framed(Some(MID), INK),
        });
    let list = open.then(|| {
        let bar = Scrollbar::new().width(16).scroller_width(8).spacing(6);
        let rows = scrollable(column(rows))
            .direction(scroll_bar::Direction::Vertical(bar))
            .style(bars);
        container(rows).max_height(320)
    });
    column![shown].push(list).spacing(6).into()
}

pub fn warning<'a, Message: 'a>(title: &'a str, why: &str) -> Element<'a, Message> {
    card(
        column![
            text(title).size(15).font(BOLD),
            text(why.to_string()).size(13)
        ]
        .spacing(4),
    )
}

/// A question about what is just above, and its answers.
pub fn question<'a, Message: 'a>(
    asked: String,
    answers: impl IntoIterator<Item = Element<'a, Message>>,
) -> Element<'a, Message> {
    let answers = row(answers).spacing(10);
    container(column![say(asked), answers].spacing(10))
        .width(Fill)
        .padding([10, 12])
        .style(|_| container::Style::default().border(line(INK)))
        .into()
}

/// In place of the button that selects.
pub fn selected<'a, Message: 'a>() -> Element<'a, Message> {
    done("Selected")
}

/// In place of a button that has nothing left to do.
pub fn done<'a, Message: 'a>(what: &'a str) -> Element<'a, Message> {
    text(what).size(13).font(BOLD).into()
}

/// A few words in a panel.
pub fn say<'a, Message: 'a>(words: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    text(words).size(13).into()
}

pub fn card<'a, Message: 'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .width(Fill)
        .padding(16)
        .style(|_| container::Style {
            background: Some(PAPER.into()),
            border: line(INK),
            ..Default::default()
        })
        .into()
}
