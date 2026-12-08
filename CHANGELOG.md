# Changelog

## 0.4.0 · 2026-12-08

- Settings link projects and boards the way Jira does: one search finds a board or a Squadron project, a board shows in several projects or a whole group at once, and a board leaves a project from its chip
- The boards of the settings page load again

## 0.3.0 · 2026-12-08

- The monday button shows only in the projects linked to monday boards, new projects included, with nothing to hide by hand
- The Hide monday buttons left the panel: remove a project's last board to take its button away

## 0.2.0 · 2026-12-08

- Where monday shows (Overview, tabs, buttons, system notifications) is now chosen in Settings › Extensions › monday.com › Where it shows: the extension's own Show in the Overview and System notification options are gone, and an earlier "off" there is not carried over
- A linked project can still keep its notifications out of the Overview or the system notifications
- The monday button of a project counts the unread notifications of its boards
- Needs Squadron 0.84.0

## 0.1.2 · 2026-12-08

- The monday page and the For you tab receive your notifications: monday refused the date Squadron asked them from

## 0.1.1 · 2026-12-08

- The boards load again: monday refused them on accounts with a 1,000,000-point minute budget
- A monday error now says what monday answered and how long to wait before trying again

## 0.1.0 · 2026-12-08

- First version: the items of the monday boards linked to a project next to its agents, as a list or a Kanban by status or by group
- An item shows its columns, description, subitems, linked items, files and updates, and goes to an agent, a new agent or an instruction written by Haiku
- A monday page in the header's Extensions menu lists your monday notifications, and the panel's For you tab those of the project
- Agents get `monday_item`, `monday_file`, `monday_boards` and `monday_search`
- Several monday accounts at once, each showing its organisation and user
