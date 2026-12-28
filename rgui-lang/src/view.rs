#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tag {
    Column,
    Row,
    Panel,
    Label,
    Button,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlexDirection {
    Row,
    #[default]
    Column,
}

impl Tag {
    #[must_use]
    pub const fn default_flex_direction(self) -> FlexDirection {
        match self {
            Self::Row => FlexDirection::Row,
            Self::Column | Self::Panel | Self::Label | Self::Button => FlexDirection::Column,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EventBinding<M> {
    pub name: &'static str,
    pub message: M,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViewNode<M> {
    pub tag: Tag,
    pub classes: Vec<String>,
    pub id: Option<String>,
    pub label: Option<String>,
    pub events: Vec<EventBinding<M>>,
    pub children: Vec<ViewNode<M>>,
}

impl<M> ViewNode<M> {
    #[must_use]
    pub fn new(tag: Tag) -> Self {
        Self {
            tag,
            classes: Vec::new(),
            id: None,
            label: None,
            events: Vec::new(),
            children: Vec::new(),
        }
    }

    #[must_use]
    pub fn class_str(mut self, classes: &str) -> Self {
        self.classes
            .extend(classes.split_whitespace().map(|class| class.to_owned()));
        self
    }

    #[must_use]
    pub fn class_dynamic(mut self, classes: impl Into<String>) -> Self {
        let classes = classes.into();
        self.classes
            .extend(classes.split_whitespace().map(|class| class.to_owned()));
        self
    }

    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use]
    pub fn label_static(mut self, label: &str) -> Self {
        self.label = Some(label.to_owned());
        self
    }

    #[must_use]
    pub fn label_dynamic(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn event(mut self, event: EventBinding<M>) -> Self {
        self.events.push(event);
        self
    }

    #[must_use]
    pub fn extend_child(mut self, children: impl IntoViewChildren<M>) -> Self {
        self.children.extend(children.into_children());
        self
    }
}

pub trait IntoViewChildren<M> {
    fn into_children(self) -> Vec<ViewNode<M>>;
}

impl<M> IntoViewChildren<M> for ViewNode<M> {
    fn into_children(self) -> Vec<ViewNode<M>> {
        vec![self]
    }
}

impl<M> IntoViewChildren<M> for Vec<ViewNode<M>> {
    fn into_children(self) -> Vec<ViewNode<M>> {
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AncestorQuery<'a> {
    pub tag: Tag,
    pub id: Option<&'a str>,
    pub classes: &'a [&'a str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StyleQuery<'a> {
    pub tag: Tag,
    pub id: Option<&'a str>,
    pub classes: &'a [&'a str],
    pub ancestors: &'a [AncestorQuery<'a>],
}
