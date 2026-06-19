//! Task row molecule used by the iteration graph view.
//!
//! Renders a single task line within a phase: parallel column indicators
//! (the task's status icon in its own column, `│` in sibling columns), the
//! task id, an optional `[Pn]` priority badge, a padded title, the status
//! badge, and any blocked/blocking indicators.

use std::fmt::{self, Display, Formatter};

use yansi::Paint;

use crate::ui::components::{
  atoms::{Badge, Icon, Id, Title},
  molecules::{Indicators, StatusBadge, row::display_width},
};

/// Max display width for task titles in iteration graph rows.
const TITLE_PAD: usize = 35;

/// Renders one task row inside a phase block of the iteration graph.
pub struct Component<'a> {
  blocked_by: &'a [String],
  col_index: usize,
  id_short: &'a str,
  is_blocked: bool,
  is_blocking: bool,
  prefix_len: usize,
  priority: Option<u8>,
  priority_pad: usize,
  status: &'a str,
  title: &'a str,
  total_cols: usize,
}

impl<'a> Component<'a> {
  /// Create a task row.
  #[allow(clippy::too_many_arguments)]
  pub fn new(
    col_index: usize,
    total_cols: usize,
    id_short: &'a str,
    title: &'a str,
    status: &'a str,
    priority: Option<u8>,
    priority_pad: usize,
    prefix_len: usize,
    blocked_by: &'a [String],
    is_blocked: bool,
    is_blocking: bool,
  ) -> Self {
    Self {
      blocked_by,
      col_index,
      id_short,
      is_blocked,
      is_blocking,
      prefix_len,
      priority,
      priority_pad,
      status,
      title,
      total_cols,
    }
  }
}

impl Display for Component<'_> {
  fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
    let theme = crate::ui::style::global();

    for col in 0..self.total_cols {
      if col == self.col_index {
        let icon = if self.is_blocked {
          Icon::blocked()
        } else {
          Icon::status(self.status)
        };
        write!(f, "{icon}")?;
      } else {
        write!(f, "{}", "\u{2502}".paint(*theme.iteration_graph_branch()))?;
      }
      if col < self.total_cols - 1 {
        write!(f, " ")?;
      }
    }

    write!(f, "  {}", Id::new(self.id_short).prefix_len(self.prefix_len))?;

    if self.priority_pad > 0 {
      let badge = priority_badge(self.priority);
      let badge_str = badge.map(|b| b.to_string()).unwrap_or_default();
      let pad = self.priority_pad.saturating_sub(display_width(&badge_str));
      write!(f, "  {badge_str}{}", " ".repeat(pad))?;
    }

    let title_style = if self.status == "cancelled" {
      *theme.task_list_title_cancelled()
    } else {
      *theme.task_list_title()
    };
    let title = Title::new(self.title, title_style)
      .max_width(TITLE_PAD)
      .pad_to(TITLE_PAD);
    write!(f, "  {title}")?;

    let status_label = if self.is_blocked { "blocked" } else { self.status };
    write!(f, "  {}", StatusBadge::new(status_label))?;

    let blocked_by_refs: Vec<&str> = self.blocked_by.iter().map(String::as_str).collect();
    let indicators = Indicators::new()
      .blocking(self.is_blocking)
      .blocked_by(blocked_by_refs)
      .prefix_len(self.prefix_len);
    let indicators_str = indicators.to_string();
    if !indicators_str.is_empty() {
      write!(f, "  {indicators_str}")?;
    }

    Ok(())
  }
}

/// Returns the maximum rendered width of a priority badge for the given
/// task priorities, or `0` if none have one.
pub fn priority_pad_width(priorities: impl IntoIterator<Item = Option<u8>>) -> usize {
  priorities
    .into_iter()
    .map(|p| priority_badge(p).map(|b| display_width(&b.to_string())).unwrap_or(0))
    .max()
    .unwrap_or(0)
}

fn priority_badge(priority: Option<u8>) -> Option<Badge> {
  let p = priority?;
  let theme = crate::ui::style::global();
  Some(Badge::new(format!("[P{p}]"), *theme.task_list_priority()))
}

#[cfg(test)]
mod tests {
  use super::*;

  fn render(c: &Component) -> String {
    yansi::disable();
    let out = c.to_string();
    yansi::enable();
    out
  }

  #[test]
  fn it_renders_blocked_icon_when_task_has_blockers() {
    let blocked = vec!["aaaaaaaa".to_string()];
    let row = Component::new(0, 1, "bbbbbbbb", "title", "open", None, 0, 2, &blocked, true, false);

    let out = render(&row);

    assert!(out.contains('\u{2297}'));
  }

  #[test]
  fn it_renders_open_status_when_blocker_relationship_is_resolved() {
    let blocked = vec!["aaaaaaaa".to_string()];
    let row = Component::new(0, 1, "bbbbbbbb", "title", "open", None, 0, 2, &blocked, false, false);

    let out = render(&row);

    assert!(out.contains('\u{25CB}'));
    assert!(out.contains("open"));
    assert!(out.contains("blocked-by"));
  }

  #[test]
  fn it_renders_pipes_in_sibling_columns() {
    let row = Component::new(1, 3, "cccccccc", "title", "open", None, 0, 2, &[], false, false);

    let out = render(&row);

    assert!(out.starts_with("\u{2502} \u{25CB} \u{2502}"));
  }

  #[test]
  fn it_renders_priority_badge_when_present() {
    let row = Component::new(0, 1, "dddddddd", "title", "open", Some(1), 4, 2, &[], false, false);

    let out = render(&row);

    assert!(out.contains("[P1]"));
  }
}
