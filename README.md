# monday.com

A [Squadron](https://github.com/akki-team/squadron) extension that shows the items of your monday.com boards next to your agents, lists your monday notifications, and gives your agents monday tools. It only reads: nothing is written to monday.

## Use

1. In monday, open your avatar › Developers › My access tokens and copy your personal API token.
2. In Settings › Extensions › monday.com, add an account: the organisation (`acme.monday.com`, or any monday link of it), your email and the token. **Test the connection** checks that the token belongs to this organisation and this email, and the list shows who each account is. Add one account per token: several organisations, or several users of one organisation, work side by side.
3. In Settings › Extensions › monday.com, search a board or a Squadron project: add boards to a project, or show a board in several projects or a whole group at once. Boards whose item ids appear in a project's commits and branches come first. The **monday** button then shows in that project's tools, and only there: remove its last board to take the button away.

The panel lists the items of the linked boards, grouped by status, with a search and a **Mine** filter. **Kanban** shows them in columns, by **Status** (the labels of each board's first status column) or by **Group**, with filters by board, status, group and people that fold away: open the panel in full screen for it. Drag a column header to move it; **monday order** puts them back. The 500 most recently updated items of each board are listed.

An item shows its status, people, group, account and other columns, its description, subitems, linked items, files and updates with their replies, which you can search. From there, or from its card on the Kanban:

- **Send to this agent** adds the whole item to the message you are writing to the agent. Its **▾** lists **New agent**, then the other open agents of the project;
- **New agent** opens Squadron's New agent window, named after the item: Haiku writes the first message and Done when from the parts you keep checked, and the item goes with the first message;
- **Turn into an instruction** asks Haiku for the instruction and how to check it is done, and adds them to your message with the item;
- a file opens in your app for it, and ↗ opens the item in monday.

### Notifications

Squadron reads your monday notifications every 2 minutes. The first read takes the last 14 days, unread as in monday; marking one read in Squadron does not change monday.

- **monday** in the header's Extensions menu opens a page with the notifications of every account, by day, each with its board, its organisation and the Squadron project linked to the board. **Last 14 days** shows them all, and **Projects** links each Squadron project to its boards;
- the **For you** tab of the panel shows those of the project's boards;
- opening a notification shows its item, from which **New agent** starts an agent in the Squadron project linked to its board;
- the unread count gets a row at the top of the Overview and counts on its tab, and on the project's tab when they all belong to one project;
- the monday button of a project counts the unread notifications of its boards;
- a system notification tells you about mentions and assignments.

In Settings › Extensions › monday.com, **Where it shows** switches the Overview, the tabs, the buttons and the system notifications for every project, and the options choose which notifications to follow and how often to check. Under them, each linked Squadron project can override any option or keep its notifications out of the Overview and the system notifications, each account can be left out, and a linked project where you hid the button says so, with **Show**.

Agents get four tools:

- `monday_item`: an item as markdown, from its id or its monday link, with the id of each file;
- `monday_file`: downloads a file of an item and gives its path; screenshots and PDFs come attached;
- `monday_boards`: the items of the boards linked to the project;
- `monday_search`: items matching some words, in every account.

## What it asks Squadron for

- `claude`, with any arguments: **Turn into an instruction** and **New agent** run Claude Code on Haiku, with no tools;
- `git`, with any arguments: reads the last commits and the branches to suggest boards;
- HTTPS requests to `api.monday.com`, monday's API;
- HTTPS requests to `files-monday-com.s3.amazonaws.com` and `prod-euc1-files-monday-com.s3.eu-central-1.amazonaws.com`, where monday keeps files, to open them and show image previews;
- `agents: read` and `agents: activity`: the open agents of the project for **Send to this agent ▾**, the state and branch of the agents launched from an item, and names the projects that show the monday button;
- `agents: show`: brings the agent you pick in those menus on screen.

The API token stays in the system keyring. Squadron adds it to the requests to `api.monday.com`, and the extension never reads it.

Needs Squadron 0.75.0 or later.

## Build

```sh
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2
cargo test
```

Then add this folder in Settings › Extensions › Add an extension › A folder on this computer.
