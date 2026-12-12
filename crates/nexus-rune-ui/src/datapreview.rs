//! File-to-dashboard preview (B5), inspired by the site-5 data
//! manuscript (`research/web-inspiration/site-5.md`): infer each
//! column's kind (Number/Date/Category/Text) with honest unique
//! and non-null counts, then show a capped detail table. The
//! sample dataset is generated deterministically — labeled, not
//! loaded from a file. Column sorting is backlog (no verified
//! press handler on the element API).

use rune::tok;
use rune::{
    AppSpec, Cx, El, TextStyle, col, oklch, oklcha, row, spacer, text,
};
use rune_kit::Kit;
use std::collections::HashSet;

/// Inferred column kinds, mirroring the reference field-inference
/// panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Number,
    Date,
    Category,
    Text,
}

impl FieldKind {
    pub fn label(self) -> &'static str {
        match self {
            FieldKind::Number => "NUMBER",
            FieldKind::Date => "DATE",
            FieldKind::Category => "CATEGORY",
            FieldKind::Text => "TEXT",
        }
    }
}

/// Inference result for one column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldInfo {
    pub name: String,
    pub kind: FieldKind,
    pub unique: usize,
    pub non_null: usize,
}

/// Distinct-value ceiling for a TEXT column to still read as a
/// CATEGORY.
pub const CATEGORY_MAX_UNIQUE: usize = 12;

/// `YYYY-MM-DD` shape check (digits and dashes in the right
/// slots). Calendar validity beyond the shape is out of scope.
fn is_date_shaped(cell: &str) -> bool {
    let b = cell.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, &c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// Infer kind + counts per column. Empty/whitespace cells count
/// toward neither `non_null` nor `unique`. A column with no
/// non-null cells infers as TEXT.
pub fn infer_fields(headers: &[String], rows: &[Vec<String>]) -> Vec<FieldInfo> {
    headers
        .iter()
        .enumerate()
        .map(|(j, name)| {
            let mut seen: HashSet<&str> = HashSet::new();
            let mut non_null = 0usize;
            let mut all_number = true;
            let mut all_date = true;
            for row in rows {
                let cell = row.get(j).map(|s| s.trim()).unwrap_or("");
                if cell.is_empty() {
                    continue;
                }
                non_null += 1;
                seen.insert(cell);
                if cell.parse::<f64>().is_err() {
                    all_number = false;
                }
                if !is_date_shaped(cell) {
                    all_date = false;
                }
            }
            let unique = seen.len();
            let kind = if non_null == 0 {
                FieldKind::Text
            } else if all_number {
                FieldKind::Number
            } else if all_date {
                FieldKind::Date
            } else if unique <= CATEGORY_MAX_UNIQUE {
                FieldKind::Category
            } else {
                FieldKind::Text
            };
            FieldInfo {
                name: name.clone(),
                kind,
                unique,
                non_null,
            }
        })
        .collect()
}

/// Built-in illustrative dataset: 316 rows × 6 columns,
/// generated deterministically (LCG) so every render agrees.
pub fn sample_dataset() -> (Vec<String>, Vec<Vec<String>>) {
    let headers: Vec<String> = ["Date", "Region", "Category", "Revenue", "Orders", "Returns"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let regions = ["North", "South", "East", "West", "Central"];
    let categories = ["Hardware", "Software", "Services", "Parts"];
    let mut state: u32 = 0x2545_F491;
    let mut next = move || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        state >> 8
    };
    let mut rows = Vec::with_capacity(SAMPLE_ROW_COUNT);
    for i in 0..SAMPLE_ROW_COUNT {
        let month = (i / 28) % 12 + 1;
        let day = i % 28 + 1;
        let cents = 10_000 + next() % 490_000;
        rows.push(vec![
            format!("2025-{month:02}-{day:02}"),
            regions[(next() % regions.len() as u32) as usize].to_string(),
            categories[(next() % categories.len() as u32) as usize].to_string(),
            format!("{}.{:02}", cents / 100, cents % 100),
            format!("{}", 1 + next() % 60),
            format!("{}", next() % 9),
        ]);
    }
    (headers, rows)
}

pub const SAMPLE_ROW_COUNT: usize = 316;
/// Rows actually rendered in the detail table (capped, honest).
pub const TABLE_VISIBLE_ROWS: usize = 8;

#[derive(Debug, Clone, Default)]
pub struct DataPreviewState {}

pub fn datapreview_view(_s: &DataPreviewState, _cx: &mut Cx<DataPreviewState>) -> El {
    let _k = Kit::neutral(true);
    let t = tok::theme(true);
    let (headers, rows) = sample_dataset();
    let fields = infer_fields(&headers, &rows);
    let header_style = TextStyle::new(11.0, 700.0).mono();
    let amber = oklch(0.78, 0.14, 75.0);
    let accent = oklch(0.74, 0.14, 245.0);

    let mut root = col()
        .key("nexus-rune-datapreview")
        .w_full()
        .padding(14.0)
        .gap(12.0)
        .radius(14.0)
        .fill(oklch(0.11, 0.012, 255.0))
        .border(1.0, oklcha(0.72, 0.15, 245.0, 0.35))
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text("FILE TO DASHBOARD · FIELD INFERENCE")
                        .font(header_style)
                        .color(t.text),
                )
                .child(spacer())
                .child(
                    text("ILLUSTRATIVE SAMPLE")
                        .font(header_style)
                        .color(amber),
                ),
        );

    for field in &fields {
        root = root.child(
            text(format!(
                "{} · {} · {} UNIQUE · {} NON-NULL",
                field.name.to_ascii_uppercase(),
                field.kind.label(),
                field.unique,
                field.non_null
            ))
            .font(TextStyle::new(11.0, 600.0).mono())
            .color(t.text),
        );
    }

    let shown = TABLE_VISIBLE_ROWS.min(rows.len());
    root = root.child(
        text(format!("SHOWING {shown} / {} ROWS", rows.len()))
            .font(header_style)
            .color(accent),
    );
    for row in rows.iter().take(shown) {
        root = root.child(
            text(row.join(" · "))
                .font(TextStyle::new(10.0, 400.0).mono())
                .color(t.text),
        );
    }

    root
}

pub fn datapreview_spec() -> AppSpec<DataPreviewState> {
    AppSpec::new(
        "NEXUS-ZT Rune Data Preview",
        (920.0, 480.0),
        DataPreviewState::default,
        datapreview_view,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn crafted() -> (Vec<String>, Vec<Vec<String>>) {
        let headers = vec![
            "Num".to_string(),
            "Day".to_string(),
            "Kind".to_string(),
            "Note".to_string(),
        ];
        let mut rows = vec![
            vec!["1.5".into(), "2025-01-01".into(), "alpha".into(), "".into()],
            vec!["2".into(), "2025-01-02".into(), "beta".into(), "first".into()],
            vec!["3".into(), "2025-01-03".into(), "alpha".into(), "".into()],
        ];
        // 13 distinct free-text notes force the TEXT kind.
        for i in 0..13 {
            rows.push(vec![
                format!("{}", i),
                format!("2025-02-{:02}", i + 1),
                "gamma".into(),
                format!("note-{i}"),
            ]);
        }
        (headers, rows)
    }

    #[test]
    fn infers_each_kind() {
        let (headers, rows) = crafted();
        let fields = infer_fields(&headers, &rows);
        assert_eq!(fields[0].kind, FieldKind::Number);
        assert_eq!(fields[1].kind, FieldKind::Date);
        assert_eq!(fields[2].kind, FieldKind::Category);
        assert_eq!(fields[3].kind, FieldKind::Text);
    }

    #[test]
    fn counts_exclude_empty_cells() {
        let (headers, rows) = crafted();
        let fields = infer_fields(&headers, &rows);
        // Note column: 2 empty of 16 rows.
        assert_eq!(fields[3].non_null, 14);
        assert_eq!(fields[3].unique, 14);
        // Kind column: alpha ×2, beta ×1, gamma ×13.
        assert_eq!(fields[2].unique, 3);
        assert_eq!(fields[2].non_null, 16);
    }

    #[test]
    fn empty_column_infere_as_text() {
        let headers = vec!["E".to_string()];
        let rows = vec![vec!["".to_string()], vec!["  ".to_string()]];
        let fields = infer_fields(&headers, &rows);
        assert_eq!(fields[0].kind, FieldKind::Text);
        assert_eq!(fields[0].non_null, 0);
    }

    #[test]
    fn sample_dataset_shape_and_inference() {
        let (headers, rows) = sample_dataset();
        assert_eq!(headers.len(), 6);
        assert_eq!(rows.len(), SAMPLE_ROW_COUNT);
        assert!(rows.iter().all(|r| r.len() == headers.len()));
        let fields = infer_fields(&headers, &rows);
        assert_eq!(fields[0].kind, FieldKind::Date);
        assert_eq!(fields[1].kind, FieldKind::Category);
        assert_eq!(fields[3].kind, FieldKind::Number);
        assert!(fields.iter().all(|f| f.non_null == SAMPLE_ROW_COUNT));
    }

    #[test]
    fn datapreview_builds_a11y_tree() {
        use rune::{Env, Runtime};
        let mut rt = Runtime::new(
            DataPreviewState::default(),
            datapreview_view,
            (920.0, 480.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);
        let tree = rt.accessibility_json().to_string();
        assert!(
            tree.contains("FIELD INFERENCE"),
            "missing header in a11y tree: {tree}"
        );
        assert!(
            tree.contains("SHOWING 8 / 316 ROWS"),
            "missing honest counts in a11y tree: {tree}"
        );
    }
}
