use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
#[repr(u32)]
pub(crate) enum SymbolGroupId {
    Recent,
    Happy,
    Sad,
    Angry,
    Surprised,
    Speechless,
    Kiss,
    Hug,
    Cute,
    Cheer,
    Cat,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct SymbolGroupDefinition {
    pub(crate) id: SymbolGroupId,
    pub(crate) label_key: &'static str,
    pub(crate) icon: &'static str,
}

pub(crate) const SYMBOL_GROUPS: &[SymbolGroupDefinition] = &[
    SymbolGroupDefinition {
        id: SymbolGroupId::Recent,
        icon: "",
        label_key: "kaomoji.recent",
    },
    SymbolGroupDefinition {
        id: SymbolGroupId::Happy,
        icon: "",
        label_key: "kaomoji.happy",
    },
    SymbolGroupDefinition {
        id: SymbolGroupId::Sad,
        icon: "",
        label_key: "kaomoji.sad",
    },
    SymbolGroupDefinition {
        id: SymbolGroupId::Angry,
        icon: "",
        label_key: "kaomoji.angry",
    },
    SymbolGroupDefinition {
        id: SymbolGroupId::Surprised,
        icon: "",
        label_key: "kaomoji.surprised",
    },
    SymbolGroupDefinition {
        id: SymbolGroupId::Speechless,
        icon: "",
        label_key: "kaomoji.speechless",
    },
    SymbolGroupDefinition {
        id: SymbolGroupId::Kiss,
        icon: "",
        label_key: "kaomoji.kiss",
    },
    SymbolGroupDefinition {
        id: SymbolGroupId::Hug,
        icon: "",
        label_key: "kaomoji.hug",
    },
    SymbolGroupDefinition {
        id: SymbolGroupId::Cute,
        icon: "",
        label_key: "kaomoji.cute",
    },
    SymbolGroupDefinition {
        id: SymbolGroupId::Cheer,
        icon: "",
        label_key: "kaomoji.cheer",
    },
    SymbolGroupDefinition {
        id: SymbolGroupId::Cat,
        icon: "",
        label_key: "kaomoji.cat",
    },
];

#[derive(Clone, Debug, serde::Deserialize)]
pub(crate) struct SymbolItem {
    pub(crate) glyph: String,
    pub(crate) name: String,
    pub(crate) search_text: String,
    pub(crate) category: SymbolGroupId,
}

pub(crate) struct SymbolData {
    pub(crate) items: Vec<SymbolItem>,
}

pub(crate) fn data() -> &'static SymbolData {
    static DATA: OnceLock<SymbolData> = OnceLock::new();
    DATA.get_or_init(|| {
        let items: Vec<SymbolItem> =
            serde_json::from_str(include_str!("../assets/data/kaomoji/kaomoji.json"))
                .expect("Failed to parse kaomoji.json");
        SymbolData { items }
    })
}

#[cfg(test)]
mod tests {
    use super::{SymbolGroupId, data};

    #[test]
    fn loads_classified_kaomoji() {
        let data = data();
        assert_eq!(data.items.len(), 196);
        assert!(
            data.items
                .iter()
                .any(|item| item.category == SymbolGroupId::Happy)
        );
        assert!(
            data.items
                .iter()
                .any(|item| item.category == SymbolGroupId::Cat)
        );
    }
}
