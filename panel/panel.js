const me = Math.random().toString(36).slice(2)
const PAGE = document.body.dataset.page === 'inbox'
const fr = (navigator.language || '').toLowerCase().startsWith('fr')

const T = fr
  ? {
      loading: 'Chargement…',
      loadingBoards: 'Chargement des tableaux…',
      loadingItem: (n) => `Chargement de ${n}…`,
      notLinked: (n) => `${n} n’est lié à aucun tableau monday`,
      notLinkedHint: 'Choisissez ses tableaux monday pour voir leurs éléments ici et les envoyer à cet agent.',
      projectsTab: 'Projets',
      projectsHint: 'Liez chaque projet Squadron à ses tableaux monday : ses agents voient alors leurs éléments et peuvent en recevoir.',
      notLinkedShort: 'Non lié',
      link: 'Lier',
      edit: 'Modifier',
      noTabs: 'Aucun projet Squadron.',
      noAccount: 'Ajoutez un compte monday dans Réglages › Extensions › monday.com : votre organisation, votre e-mail et un jeton d’API personnel.',
      setup: 'Tableaux monday de ce projet',
      setupHint: 'Le panneau montre les éléments des tableaux choisis. Les tableaux dont des éléments sont cités dans les commits et les branches viennent en premier.',
      filter: 'Filtrer les tableaux',
      mentions: (n) => `${n} mention${n > 1 ? 's' : ''}`,
      save: 'Enregistrer',
      cancel: 'Annuler',
      boards: 'Tableaux',
      search: 'Chercher un élément',
      mine: 'À moi',
      mineOnly: 'Seulement les miens',
      noItems: 'Aucun élément sur ces tableaux.',
      noMatch: 'Aucun élément ne correspond.',
      refresh: 'Recharger',
      settings: 'Choisir les tableaux monday',
      hide: 'Masquer monday pour ce projet',
      back: 'Retour',
      list: 'Liste',
      board: 'Kanban',
      view: 'Vue',
      by: 'Colonnes par',
      byStatus: 'Statut',
      byGroup: 'Groupe',
      brief: 'En faire une consigne',
      briefHint: 'Haiku écrit la consigne et le critère de fin, puis l’ajoute à votre message avec l’élément.',
      launch: 'Lancer un agent',
      launchHint: 'Ouvre la fenêtre Nouvel agent, que Haiku remplit à partir de l’élément.',
      launching: 'Haiku prépare la consigne…',
      launched: (name) => `Agent « ${name} » lancé.`,
      agent: 'Agent',
      agentHint: 'Lancer un nouvel agent ou reprendre un agent de cet élément',
      launchNew: 'Lancer un nouvel agent',
      resumeHead: 'Reprendre un agent',
      states: { working: 'En cours', waiting: 'Vous attend', done: 'Terminé', interrupted: 'Interrompu', error: 'En erreur' },
      archived: 'Archivé',
      inserted: 'Ajouté à votre message.',
      forYou: 'Pour vous',
      unread: 'Non lus',
      recent: '14 derniers jours',
      markAll: 'Tout marquer comme lu',
      markRead: 'Marquer comme lu ici, monday garde son propre état',
      markUnread: 'Marquer comme non lu',
      nothingNew: 'Rien de nouveau pour vous dans monday.',
      nothingYet: 'Rien pour vous dans monday ces 14 derniers jours.',
      caughtUp: 'Vous êtes à jour',
      quiet: 'Deux semaines calmes',
      seeRecent: 'Voir les 14 derniers jours →',
      lz: { assigned: 'Assigné', mention: 'Mentionné', comment: 'Update', status: 'Statut', other: 'Notification' },
      today: 'Aujourd’hui',
      yesterday: 'Hier',
      earlier: 'Plus tôt',
      sendHere: 'Envoyer à cet agent',
      sendHereHint: 'L’élément va dans le message que vous écrivez à cet agent',
      chooseAgent: 'Un autre agent du projet, ou un nouveau',
      newAgent: 'Nouvel agent',
      newAgentHint: 'Haiku écrit le premier message à partir de l’élément',
      searchAgent: 'Chercher un agent',
      noAgentMatch: 'Aucun agent ne correspond.',
      openOnly: 'Agents ouverts du projet, les archivés n’y sont pas.',
      fromItem: 'lancé depuis cet élément',
      pageNoSend: 'Liez son tableau à un projet Squadron (onglet Projets) pour lancer un agent d’ici.',
      briefing: 'Haiku écrit la consigne…',
      description: 'Description',
      subitems: 'Sous-éléments',
      linked: 'Éléments liés',
      files: 'Fichiers',
      updates: 'Updates',
      searchUpdates: 'Chercher dans les updates',
      newest: 'Récentes',
      oldest: 'Anciennes',
      noUpdateMatch: 'Aucune update ne correspond.',
      showMore: 'Afficher plus',
      showLess: 'Afficher moins',
      replies: (n) => `${n} réponse${n > 1 ? 's' : ''}`,
      moreFields: (n) => `${n} autre${n > 1 ? 's' : ''} colonne${n > 1 ? 's' : ''}`,
      fewerFields: 'Moins de colonnes',
      noUpdate: 'Aucune update.',
      people: 'Personnes',
      creator: 'Créé par',
      status: 'Statut',
      group: 'Groupe',
      boardField: 'Tableau',
      account: 'Compte',
      allBoards: 'Tous les tableaux',
      show: 'Afficher',
      updated: 'Mis à jour',
      unassigned: 'Personne',
      opening: 'Ouverture…',
      openInMonday: 'Ouvrir dans monday',
      noBoards: 'Aucun tableau visible avec ce compte.',
      shown: (shown, total) => `${shown} sur ${total}`,
      count: (n) => `${n} élément${n > 1 ? 's' : ''}`,
      reset: 'Réinitialiser les filtres',
      filters: 'Filtres',
      columns: 'Colonnes',
      hideFilters: 'Masquer les filtres',
      showFilters: 'Afficher les filtres',
      mondayOrder: 'Ordre de monday',
      dragColumn: 'Glissez pour déplacer la colonne',
      hideDone: 'Masquer les terminés',
      capped: (n) => `Les ${n} éléments mis à jour le plus récemment par tableau.`,
    }
  : {
      loading: 'Loading…',
      loadingBoards: 'Loading the boards…',
      loadingItem: (n) => `Loading ${n}…`,
      notLinked: (n) => `${n} isn’t linked to a monday board`,
      notLinkedHint: 'Pick its monday boards to see their items here and send them to this agent.',
      projectsTab: 'Projects',
      projectsHint: 'Link each Squadron project to its monday boards: its agents then see their items and can receive them.',
      notLinkedShort: 'Not linked',
      link: 'Link',
      edit: 'Edit',
      noTabs: 'No Squadron project.',
      noAccount: 'Add a monday account in Settings › Extensions › monday.com: your organisation, your email and a personal API token.',
      setup: 'monday boards of this project',
      setupHint: 'The panel shows the items of the boards you choose. Boards whose items are cited in commits and branches come first.',
      filter: 'Filter boards',
      mentions: (n) => `${n} mention${n > 1 ? 's' : ''}`,
      save: 'Save',
      cancel: 'Cancel',
      boards: 'Boards',
      search: 'Search an item',
      mine: 'Mine',
      mineOnly: 'Mine only',
      noItems: 'No item on these boards.',
      noMatch: 'No item matches.',
      refresh: 'Reload',
      settings: 'Choose the monday boards',
      hide: 'Hide monday for this project',
      back: 'Back',
      list: 'List',
      board: 'Kanban',
      view: 'View',
      by: 'Columns by',
      byStatus: 'Status',
      byGroup: 'Group',
      brief: 'Turn into an instruction',
      briefHint: 'Haiku writes the instruction and how to check it is done, then adds it to your message with the item.',
      launch: 'Launch agent',
      launchHint: 'Opens the New agent window, filled by Haiku from the item.',
      launching: 'Haiku is preparing the instructions…',
      launched: (name) => `Agent “${name}” started.`,
      agent: 'Agent',
      agentHint: 'Launch a new agent or resume an agent of this item',
      launchNew: 'Launch a new agent',
      resumeHead: 'Resume an agent',
      states: { working: 'Working', waiting: 'Waiting for you', done: 'Done', interrupted: 'Interrupted', error: 'Error' },
      archived: 'Archived',
      inserted: 'Added to your message.',
      forYou: 'For you',
      unread: 'Unread',
      recent: 'Last 14 days',
      markAll: 'Mark all as read',
      markRead: 'Mark as read here, monday keeps its own state',
      markUnread: 'Mark as unread',
      nothingNew: 'Nothing new for you in monday.',
      nothingYet: 'Nothing for you in monday over the last 14 days.',
      caughtUp: 'All caught up',
      quiet: 'Quiet fortnight',
      seeRecent: 'See the last 14 days →',
      lz: { assigned: 'Assigned', mention: 'Mentioned', comment: 'Update', status: 'Status', other: 'Notification' },
      today: 'Today',
      yesterday: 'Yesterday',
      earlier: 'Earlier',
      sendHere: 'Send to this agent',
      sendHereHint: 'The item goes into the message you are writing to this agent',
      chooseAgent: 'Another agent of the project, or a new one',
      newAgent: 'New agent',
      newAgentHint: 'Haiku writes the first message from the item',
      searchAgent: 'Search an agent',
      noAgentMatch: 'No agent matches.',
      openOnly: 'Open agents of the project, archived ones are not listed.',
      fromItem: 'from this item',
      pageNoSend: 'Link its board to a Squadron project (Projects tab) to start an agent from here.',
      briefing: 'Haiku is writing the instruction…',
      description: 'Description',
      subitems: 'Subitems',
      linked: 'Linked items',
      files: 'Files',
      updates: 'Updates',
      searchUpdates: 'Search the updates',
      newest: 'Newest',
      oldest: 'Oldest',
      noUpdateMatch: 'No update matches.',
      showMore: 'Show more',
      showLess: 'Show less',
      replies: (n) => `${n} repl${n > 1 ? 'ies' : 'y'}`,
      moreFields: (n) => `${n} more column${n > 1 ? 's' : ''}`,
      fewerFields: 'Fewer columns',
      noUpdate: 'No update.',
      people: 'People',
      creator: 'Created by',
      status: 'Status',
      group: 'Group',
      boardField: 'Board',
      account: 'Account',
      allBoards: 'All boards',
      show: 'Show',
      updated: 'Updated',
      unassigned: 'Nobody',
      opening: 'Opening…',
      openInMonday: 'Open in monday',
      noBoards: 'No board visible with this account.',
      shown: (shown, total) => `${shown} of ${total}`,
      count: (n) => `${n} item${n > 1 ? 's' : ''}`,
      reset: 'Reset filters',
      filters: 'Filters',
      columns: 'Columns',
      hideFilters: 'Hide the filters',
      showFilters: 'Show the filters',
      mondayOrder: 'monday order',
      dragColumn: 'Drag to move the column',
      hideDone: 'Hide done',
      capped: (n) => `The ${n} most recently updated items per board.`,
    }

const emptyFilters = () => ({ mine: false, people: [], hidden: { status: [], group: [] } })

const state = {
  view: 'loading',
  layout: 'list',
  by: 'status',
  rail: true,
  order: [],
  project: '',
  accounts: [],
  sources: [],
  launched: {},
  menu: '',
  menuFor: null,
  peek: '',
  data: null,
  loading: false,
  query: '',
  source: '',
  f: emptyFilters(),
  item: null,
  updateQuery: '',
  openUpdates: new Set(),
  allFields: false,
  thumbs: {},
  newest: true,
  error: '',
  note: '',
  busy: '',
  boards: {},
  mentions: {},
  chosen: [],
  filter: '',
  tab: 'boards',
  events: [],
  seen: new Set(),
  evFilter: 'unread',
  peers: null,
  agentQuery: '',
  pageTab: 'events',
  links: null,
  editing: null,
}

const send = (type, extra = {}) => squadron.send({ ...extra, type, to: me })

let kept = ''
const snapshot = () => JSON.stringify({ source: state.source, f: state.f })
let placed = ''

function remember() {
  if (!PAGE && !state.project) return
  if (![PAGE ? 'inbox' : 'boards', 'item'].includes(state.view)) return
  const now = JSON.stringify({ tab: PAGE ? state.pageTab : state.tab, filter: state.evFilter, item: state.view === 'item' && state.item ? { account: state.item.account, id: state.item.id, name: state.item.name } : null })
  if (now === placed) return
  placed = now
  send('place', { place: JSON.parse(now) })
}

function reopen(p = {}) {
  if (p.filter === 'all') state.evFilter = 'all'
  if (p.item?.id && state.accounts.some((a) => a.id === p.item.account)) openItem(p.item.account, p.item.id, p.item.name)
}

function keep() {
  const now = snapshot()
  if (!state.project || now === kept) return
  kept = now
  send('filters', { filters: JSON.parse(now) })
}

function restore(saved = {}) {
  const empty = emptyFilters()
  const f = saved.f || {}
  const list = (v) => (Array.isArray(v) ? v.filter((x) => typeof x === 'string') : [])
  state.source = state.sources.some((s) => sourceId(s) === saved.source) ? saved.source : ''
  state.f = { mine: f.mine === true, people: list(f.people), hidden: Object.fromEntries(Object.keys(empty.hidden).map((k) => [k, list(f.hidden?.[k])])) }
  kept = snapshot()
}

function h(tag, props = {}, ...children) {
  const el = document.createElement(tag)
  for (const [k, v] of Object.entries(props)) {
    if (v === undefined || v === null || v === false) continue
    if (k.startsWith('on')) el.addEventListener(k.slice(2), v)
    else if (k === 'class') el.className = v
    else if (k === 'style') el.style.cssText = v
    else if (k === 'checked' || k === 'value') el[k] = v
    else el.setAttribute(k, v === true ? '' : v)
  }
  for (const child of children.flat(Infinity)) if (child !== null && child !== undefined && child !== false) el.append(child instanceof Node ? child : String(child))
  return el
}

function svg(size, path, cls) {
  const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  s.setAttribute('width', size)
  s.setAttribute('height', size)
  s.setAttribute('viewBox', '0 0 24 24')
  s.setAttribute('aria-hidden', 'true')
  if (cls) s.setAttribute('class', cls)
  s.innerHTML = path
  return s
}

const initials = (name) =>
  (name || '?')
    .split(/\s+/)
    .map((w) => w[0])
    .slice(0, 2)
    .join('')
    .toUpperCase()

const toggle = (list, v) => (list.includes(v) ? list.filter((x) => x !== v) : [...list, v])
const sourceId = (s) => `${s.account}:${s.board}`
const inSource = (t, s) => t.account === s.account && t.board === s.board
const accountOf = (id) => state.accounts.find((a) => a.id === id)
const many = () => state.accounts.length > 1

function acct(id, full) {
  const a = accountOf(id)
  if (!a) return null
  return h('span', { class: 'acct', title: `${a.user} · ${a.org} (${a.slug}.monday.com)` }, h('b', {}, a.org), full && h('span', {}, `· ${a.user}`))
}

function sdot(color) {
  return h('span', { class: 'sdot', style: `background:${color || 'var(--surface-3)'}` })
}

function pill(label, color) {
  return h('span', { class: 'mstatus' }, sdot(color), label || '—')
}

function avatar(name, mine) {
  if (!name) return h('span', { class: 'who nobody', title: T.unassigned }, '?')
  return h('span', { class: `who${mine ? ' mine' : ''}`, title: name }, initials(name))
}

function faces(people, mineName) {
  if (!people.length) return avatar('')
  return h('span', { class: 'faces' }, people.slice(0, 3).map((p) => avatar(p, p === mineName)))
}

const keyOf = (t) => (t.boardName || '').split(/\s+/).map((w) => w[0]).join('').slice(0, 3).toUpperCase()
const columnOf = (t) => (state.by === 'group' ? t.group : t.status)
const colorOf = (name) => (state.by === 'group' ? state.data?.groups : state.data?.columns)?.find((c) => c.name === name)?.color

function rank(name) {
  const custom = state.order.indexOf(name)
  if (custom >= 0) return custom
  const native = ((state.by === 'group' ? state.data?.groups : state.data?.columns) ?? []).findIndex((c) => c.name === name)
  return native >= 0 ? 1000 + native : 2000
}

function columnsOf(list, board = false) {
  const names = board ? ((state.by === 'group' ? state.data?.groups : state.data?.columns) ?? []).map((c) => c.name) : []
  const groups = names.map((name) => ({ name, items: [] }))
  for (const t of list) {
    const g = groups.find((g) => g.name === columnOf(t))
    if (g) g.items.push(t)
    else groups.push({ name: columnOf(t), items: [t] })
  }
  return groups.sort((a, b) => rank(a.name) - rank(b.name))
}

function move(name, before) {
  const names = columnsOf(state.data?.items ?? [], true).map((g) => g.name)
  const next = names.filter((n) => n !== name)
  const at = before === null ? next.length : next.indexOf(before)
  next.splice(at < 0 ? next.length : at, 0, name)
  if (next.join('\n') === names.join('\n')) return
  state.order = next
  send('order', { order: next, by: state.by })
  render()
}

function drag(event, name) {
  if (event.button !== 0) return
  const box = event.currentTarget.closest('.columns')
  const sections = [...box.querySelectorAll(':scope > section')]
  const from = event.currentTarget.closest('section')
  const start = event.clientX
  let target = undefined
  const mark = (x) => {
    sections.forEach((s) => s.classList.remove('drop-before', 'drop-after'))
    const after = sections.find((s) => {
      const r = s.getBoundingClientRect()
      return x < r.left + r.width / 2
    })
    target = after ? after.getAttribute('aria-label') : null
    if (after) after.classList.add('drop-before')
    else sections.at(-1)?.classList.add('drop-after')
  }
  const moveHandler = (e) => {
    if (Math.abs(e.clientX - start) < 6 && target === undefined) return
    from.classList.add('dragging')
    mark(e.clientX)
  }
  const up = () => {
    removeEventListener('pointermove', moveHandler)
    removeEventListener('pointerup', up)
    from.classList.remove('dragging')
    sections.forEach((s) => s.classList.remove('drop-before', 'drop-after'))
    if (target !== undefined && target !== name) move(name, target)
  }
  addEventListener('pointermove', moveHandler)
  addEventListener('pointerup', up)
}

function load() {
  state.loading = true
  state.error = ''
  send('items')
  render()
}

function openItem(account, id, name = '') {
  state.view = 'item'
  state.item = { account, id, name, loading: true }
  state.updateQuery = ''
  state.openUpdates = new Set()
  state.allFields = false
  state.error = ''
  state.note = ''
  state.busy = ''
  send('item', { account, id })
  render()
  scrollTo(0, 0)
}

function spinner(label, small) {
  return h('div', { class: small ? 'loading small' : 'loading' }, h('span', { class: 'spinner' }), label && h('span', {}, label))
}

function openSetup() {
  state.view = 'setup'
  state.chosen = state.sources.map((s) => ({ ...s }))
  state.filter = ''
  for (const a of state.accounts) if (!state.boards[a.id]) send('boards', { account: a.id })
  render()
}

function launch(t) {
  state.menu = ''
  state.peek = ''
  state.busy = `launch:${t.id}`
  state.error = ''
  state.note = state.view === 'item' ? T.launching : ''
  send('launch', { account: t.account, id: t.id, name: t.name, board: t.board })
  render()
}

squadron.on((msg) => {
  if (!msg || (msg.to !== me && msg.to !== '*')) return
  switch (msg.type) {
    case 'changed':
      return send('ready')
    case 'init':
      state.events = msg.events || []
      if (msg.page) {
        const first = state.view === 'loading'
        state.accounts = msg.accounts
        state.view = state.view === 'item' ? 'item' : 'inbox'
        send('links')
        if (first) {
          if (msg.place?.tab === 'projects') state.pageTab = 'projects'
          reopen(msg.place)
        }
        break
      }
      state.project = msg.project
      state.agent = msg.agent || ''
      state.accounts = msg.accounts
      state.sources = msg.sources
      state.launched = msg.launched || {}
      state.layout = msg.view === 'board' ? 'board' : 'list'
      state.by = msg.by === 'group' ? 'group' : 'status'
      state.rail = msg.rail !== false
      state.order = msg.order || []
      state.boards = {}
      restore(msg.filters)
      if (!msg.accounts.length) state.view = 'noAccount'
      else if (!msg.sources.length) state.view = 'welcome'
      else {
        const p = msg.place || {}
        state.view = 'boards'
        state.tab = p.tab === 'foryou' ? 'foryou' : 'boards'
        load()
        reopen(p)
        return
      }
      break
    case 'items':
      state.data = msg
      state.loading = false
      break
    case 'item':
      if (state.view !== 'item' || state.item?.id !== msg.item.id) return
      state.item = msg.item
      for (const f of msg.item.files) if (f.image && f.size < 4e6 && !(f.id in state.thumbs)) (state.thumbs[f.id] = ''), send('thumb', { account: msg.item.account, id: f.id })
      break
    case 'by':
      state.order = msg.order || []
      break
    case 'thumb':
      state.thumbs[msg.id] = msg.url
      break
    case 'opened':
    case 'launch':
      state.busy = ''
      if (msg.type === 'launch') state.note = ''
      break
    case 'launched':
      if (msg.project !== state.project) return
      state.launched = msg.launched || state.launched
      if (state.view === 'item' && state.item?.id === msg.id) state.note = T.launched(msg.agent)
      break
    case 'agents':
      state.launched = msg.launched || {}
      break
    case 'events':
      state.events = msg.events || []
      break
    case 'peers':
      state.peers = msg.agents || []
      return floating()
    case 'inserted':
    case 'briefed':
      state.busy = ''
      state.note = T.inserted
      break
    case 'boards':
      state.boards[msg.account] = msg.boards
      state.mentions = { ...state.mentions, ...msg.mentions }
      break
    case 'links':
      state.links = msg.projects || []
      state.editing = null
      break
    case 'sources':
      state.sources = msg.sources
      state.view = state.sources.length ? 'boards' : 'welcome'
      state.data = null
      restore()
      if (state.sources.length) load()
      break
    case 'resumed':
    case 'read':
    case 'sent':
    case 'hidden':
    case 'filters':
    case 'place':
    case 'rail':
    case 'order':
    case 'view':
      return
    case 'error':
      if (msg.for === 'thumb') return
      if (msg.for === 'boards') state.boards[msg.account || ''] = []
      if (msg.for === 'items') {
        state.loading = false
        state.data = { items: [], columns: [], groups: [], errors: [msg.message] }
      } else if (msg.for === 'item') state.item = { ...state.item, loading: false, failed: true }
      state.busy = ''
      state.note = ''
      state.error = msg.for === 'items' ? '' : msg.message
      if (msg.for === 'filters' || msg.for === 'place') state.error = ''
      break
  }
  render()
})

const KINDS = ['assigned', 'mention', 'comment', 'status', 'other']

const ownEvents = () => (PAGE ? state.events : state.events.filter((e) => e.folder === state.project))
const unreadCount = () => ownEvents().filter((e) => e.unread).length
const shownEvents = () => ownEvents().filter((e) => state.evFilter !== 'unread' || e.unread || state.seen.has(e.id))

function markRead(list, unread = false) {
  const ids = list.filter((e) => e.unread !== unread).map((e) => e.id)
  if (!ids.length) return
  for (const e of list) {
    e.unread = unread
    state.seen.add(e.id)
  }
  send('read', { ids, unread })
}

function openEvent(e) {
  markRead(state.events.filter((x) => x.unread && x.account === e.account && x.item === e.item))
  openItem(e.account, e.item, e.title)
}

function grouped(list) {
  const out = []
  for (const e of list) {
    const prev = out.at(-1)
    if (prev && prev.who === e.who && prev.item === e.item && prev.account === e.account && prev.last - e.at < 600000) {
      prev.list.push(e)
      prev.unread ||= e.unread
      prev.last = e.at
    } else out.push({ ...e, list: [e], last: e.at })
  }
  return out
}

function dayOf(at) {
  const days = Math.round((new Date().setHours(0, 0, 0, 0) - new Date(at).setHours(0, 0, 0, 0)) / 864e5)
  return days <= 0 ? T.today : days === 1 ? T.yesterday : T.earlier
}

function eventRow(g) {
  const stop = (fn) => (ev) => (ev.stopPropagation(), fn())
  const kinds = KINDS.filter((k) => g.list.some((e) => e.kind === k))
  const said = g.list.find((e) => e.text)
  return h(
    'div',
    { class: `ev${g.unread ? ' unread' : ''}`, role: 'button', tabindex: '0', onclick: () => openEvent(g), onkeydown: (k) => k.key === 'Enter' && openEvent(g) },
    h('span', { class: 'evdot' }),
    avatar(g.who),
    h(
      'div',
      { class: 'what' },
      h('div', { class: 'l1' }, h('b', {}, g.who), kinds.map((k) => h('span', { class: `lz ${k}` }, T.lz[k])), g.status && h('span', { class: 'st' }, '→ ', pill(g.status, g.color))),
      h('div', { class: 'l2' }, h('span', { class: 'jk', title: g.boardName }, g.boardName), h('span', { class: 'title' }, g.title), many() && acct(g.account), PAGE && g.project && h('span', { class: 'pj' }, g.project)),
      said && h('div', { class: 'bubble' }, h('div', { class: 'cl' }, mentionsIn(said.text))),
    ),
    h('span', { class: 'when' }, ago(g.at)),
    h(
      'span',
      { class: 'acts' },
      g.unread
        ? h('button', { class: 'icon', title: T.markRead, 'aria-label': T.markRead, onclick: stop(() => (markRead(g.list), render())) }, '✓')
        : h('button', { class: 'icon', title: T.markUnread, 'aria-label': T.markUnread, onclick: stop(() => (markRead(g.list, true), render())) }, '●'),
    ),
  )
}

function mentionsIn(text) {
  return text.split(/(@[A-Z][\w-]+(?: [A-Z][\w-]+)?)/).map((part, i) => (i % 2 ? h('span', { class: 'at' }, part) : part))
}

function timeline() {
  const list = grouped(shownEvents())
  if (!list.length) return eventsEmpty()
  const days = new Map()
  for (const g of list) {
    const d = dayOf(g.at)
    if (!days.has(d)) days.set(d, [])
    days.get(d).push(g)
  }
  return [...days].map(([d, l]) => [h('h3', { class: 'day' }, d), l.map(eventRow)])
}

function eventTools() {
  const n = unreadCount()
  const events = state.pageTab === 'events'
  const seg = (value, ...label) => h('button', { 'aria-pressed': String(events && state.evFilter === value), onclick: () => ((state.evFilter = value), (state.pageTab = 'events'), render()) }, ...label)
  const loose = (state.links || []).filter((p) => !p.sources.length).length
  return h(
    'div',
    { class: 'tools' },
    h('span', { class: 'segments' }, seg('unread', T.unread, n > 0 && h('span', { class: 'ucount' }, n)), seg('all', T.recent)),
    h('span', { class: 'spacer' }),
    events && n > 0 && h('button', { class: 'reset', onclick: () => (markRead(ownEvents()), render()) }, T.markAll),
    PAGE && h('span', { class: 'segments' }, h('button', { 'aria-pressed': String(!events), onclick: () => ((state.pageTab = 'projects'), render()) }, T.projectsTab, loose > 0 && h('span', { class: 'ncount' }, loose))),
  )
}

function eventsEmpty() {
  const unread = state.evFilter === 'unread'
  return h(
    'div',
    { class: 'calm' },
    h('span', { class: unread ? 'mark done' : 'mark' }, svg(20, unread ? '<path d="M5 12.5l4.5 4.5L19 7.5"/>' : '<path d="M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15z"/><path d="M10 20.5a2 2 0 0 0 4 0"/>')),
    h('p', { class: 'big' }, unread ? T.caughtUp : T.quiet),
    h('p', { class: 'sub' }, unread ? T.nothingNew : T.nothingYet),
    unread && h('button', { class: 'see', onclick: () => ((state.evFilter = 'all'), render()) }, T.seeRecent),
  )
}

function tabs() {
  const title = state.sources.length === 1 ? state.sources[0].name : T.boards
  const n = unreadCount()
  const tab = (value, ...label) => h('button', { 'aria-pressed': String(state.tab === value), onclick: () => ((state.tab = value), render()) }, ...label)
  return h('span', { class: 'segments tabs' }, tab('boards', title), tab('foryou', T.forYou, n > 0 && h('span', { class: 'ucount' }, n)))
}

function forYouView() {
  return [h('div', { class: 'bar' }, tabs()), eventTools(), h('div', { class: 'body events' }, timeline())]
}

function inboxView() {
  if (state.pageTab === 'projects') return [eventTools(), linksView()]
  return [eventTools(), h('div', { class: 'body events' }, timeline())]
}

function bar(title, ...buttons) {
  return h('div', { class: 'bar' }, h('h2', {}, title), ...buttons)
}

function logo() {
  return svg(22, '<path d="M3.2 17.2a2.2 2.2 0 0 1-1.9-3.3l4.4-7.6a2.2 2.2 0 1 1 3.8 2.2l-4.4 7.6a2.2 2.2 0 0 1-1.9 1.1z" fill="#ff3d57"/><path d="M10.3 17.2a2.2 2.2 0 0 1-1.9-3.3l4.4-7.6a2.2 2.2 0 1 1 3.8 2.2l-4.4 7.6a2.2 2.2 0 0 1-1.9 1.1z" fill="#ffcb00"/><circle cx="19.6" cy="15" r="2.3" fill="#00d647"/>', 'logo')
}

function welcome() {
  const name = state.project.replace(/\/+$/, '').split('/').pop()
  return [
    bar('monday.com'),
    h(
      'div',
      { class: 'body' },
      h('div', { class: 'calm' }, h('span', { class: 'mark done' }, logo()), h('p', { class: 'big' }, T.notLinked(name)), h('p', { class: 'sub' }, T.notLinkedHint), h('button', { class: 'primary go', onclick: openSetup }, T.settings), h('button', { class: 'see quiet', onclick: () => send('hide') }, T.hide)),
    ),
  ]
}

function editLinks(p) {
  state.editing = p.folder
  state.chosen = p.sources.map((s) => ({ ...s }))
  state.filter = ''
  for (const a of state.accounts) if (!state.boards[a.id]) send('boards', { account: a.id, folder: p.folder })
  render()
}

function linkRow(p) {
  const editing = state.editing === p.folder
  const head = h(
    'div',
    { class: 'phead' },
    h('span', { class: 'pdot', style: p.color && `background:${p.color}` }),
    h('span', { class: 'pname' }, p.name),
    p.sources.length ? h('span', { class: 'links' }, p.sources.map((s) => h('span', { class: 'jchip' }, many() && h('b', {}, accountOf(s.account)?.org), s.name))) : h('span', { class: 'unlinked' }, T.notLinkedShort),
    !editing && h('button', { class: p.sources.length ? 'ghost' : '', onclick: () => editLinks(p) }, p.sources.length ? T.edit : T.link),
  )
  if (!editing) return h('div', { class: 'prow' }, head)
  return h(
    'div',
    { class: 'prow' },
    head,
    h(
      'div',
      { class: 'inner' },
      h('div', { class: 'tools' }, filterInput('.inner .tools input')),
      pickers(),
      h('div', { class: 'end' }, h('button', { class: 'ghost', onclick: () => ((state.editing = null), render()) }, T.cancel), h('button', { class: 'primary', onclick: () => ((p.sources = state.chosen), (state.editing = null), send('sources', { folder: p.folder, sources: state.chosen }), render()) }, T.save)),
    ),
  )
}

function linksView() {
  if (!state.links) return h('div', { class: 'body' }, spinner())
  const sorted = [...state.links].sort((a, b) => (a.sources.length > 0) - (b.sources.length > 0))
  return h('div', { class: 'body' }, h('p', { class: 'note' }, T.projectsHint), sorted.length ? h('div', { class: 'plist' }, sorted.map(linkRow)) : h('p', { class: 'empty' }, T.noTabs))
}

function noAccount() {
  return [bar('monday.com'), h('div', { class: 'body' }, h('p', { class: 'note' }, T.noAccount))]
}

function scope() {
  const source = state.sources.find((s) => sourceId(s) === state.source)
  const all = state.data?.items ?? []
  return source ? all.filter((t) => inSource(t, source)) : all
}

function everyone(list) {
  const names = [...new Set(list.flatMap((t) => t.people))].sort()
  return [...names, ...(list.some((t) => !t.people.length) ? [''] : [])]
}

function visible() {
  const q = state.query.trim().toLowerCase()
  const f = state.f
  return scope().filter(
    (t) =>
      (!f.mine || t.mine) &&
      (!f.people.length || f.people.some((p) => (p ? t.people.includes(p) : !t.people.length))) &&
      !f.hidden.status.includes(t.status) &&
      !f.hidden.group.includes(t.group) &&
      (!q || `${t.id} ${t.name}`.toLowerCase().includes(q)),
  )
}

const filtered = () => {
  const f = state.f
  return f.mine || f.people.length || state.query.trim() || Object.values(f.hidden).some((l) => l.length)
}

function reset() {
  state.f = emptyFilters()
  state.query = ''
  render()
}

const myName = (t) => accountOf(t.account)?.user

function itemRow(t) {
  return h(
    'button',
    { class: 'row', onclick: () => openItem(t.account, t.id, t.name), title: [t.boardName, t.group].join(' · ') },
    state.sources.length > 1 && h('span', { class: 'btag', title: t.boardName }, keyOf(t)),
    h('span', { class: 'title' }, t.name),
    t.subitems > 0 && h('span', { class: 'subs', title: T.subitems }, `↳ ${t.subitems}`),
    faces(t.people, myName(t)),
  )
}

function list() {
  const box = h('div', { class: 'body', id: 'list' })
  if (state.loading && !state.data) return skeleton(box, false), box
  for (const e of state.data?.errors ?? []) box.append(h('p', { class: 'bad' }, e))
  if (state.error) box.append(h('p', { class: 'bad' }, state.error))
  const shown = visible()
  if (!shown.length) box.append(h('p', { class: 'empty' }, state.data?.items.length ? T.noMatch : T.noItems))
  for (const g of columnsOf(shown)) box.append(h('h3', {}, sdot(colorOf(g.name)), g.name, h('small', {}, g.items.length)), ...g.items.map(itemRow))
  if (state.data?.capped) box.append(h('p', { class: 'faint' }, T.capped(state.data.capped)))
  return box
}

function spark() {
  return svg(13, '<path d="M12 3l2.4 5.6L20 11l-5.6 2.4L12 19l-2.4-5.6L4 11l5.6-2.4z"/>')
}

const lang = fr ? 'fr' : 'en'
const UNITS = [
  ['day', 86400000],
  ['hour', 3600000],
  ['minute', 60000],
]

function ago(at) {
  const ms = Date.now() - at
  const [unit, size] = UNITS.find(([, size]) => ms >= size) || ['second', 1000]
  return new Intl.RelativeTimeFormat(lang, { numeric: 'auto' }).format(-Math.floor(ms / size), unit)
}

const stamp = (at) => new Date(at).toLocaleString(lang, { dateStyle: 'medium', timeStyle: 'short' })
const when = (at) => (Date.now() - at < 30 * 86400000 ? ago(at) : new Date(at).toLocaleDateString(lang, { day: 'numeric', month: 'short', year: 'numeric' }))

const agentsOf = (t) => state.launched[`${t.account}:${t.id}`] || []
const stateOf = (a) => (a.archived ? 'archived' : a.status)
const labelOf = (a) => (a.archived ? T.archived : T.states[a.status] || a.status)
const dot = (a) => h('span', { class: `adot ${stateOf(a)}` })

function chevron() {
  return svg(12, '<path d="M6 9l6 6 6-6"/>', 'chevron')
}

function agentButton(t, where) {
  const busy = state.busy === `launch:${t.id}`
  const agents = agentsOf(t)
  const primary = where === 'item'
  const spin = busy && h('span', { class: 'spin' }, '↻')
  if (!agents.length) return primary ? h('button', { class: 'primary', disabled: !!state.busy, title: T.launchHint, onclick: () => launch(t) }, spin, T.launch) : h('button', { class: 'action', disabled: !!state.busy, title: T.launchHint, onclick: () => launch(t) }, spin || spark(), T.launch)
  const id = `${where}:${t.account}:${t.id}`
  const open = (e) => {
    e.stopPropagation()
    state.menu = state.menu === id ? '' : id
    state.menuFor = t
    if (state.menu) send('agents')
    floating()
  }
  return h('button', { class: `agentbtn ${primary ? 'primary' : 'action'}`, 'data-menu': id, 'aria-haspopup': 'menu', 'aria-expanded': String(state.menu === id), disabled: !!state.busy, title: T.agentHint, onclick: open }, spin || dot(agents[0]), T.agent, h('span', { class: 'n' }, agents.length), chevron())
}

const layer = document.body.appendChild(h('div', { id: 'layer' }))
const clamp = (v, lo, hi) => Math.max(lo, Math.min(v, hi))

function place(menu, anchor) {
  const r = anchor.getBoundingClientRect()
  const m = menu.getBoundingClientRect()
  menu.style.left = `${clamp(r.left, 8, innerWidth - m.width - 8)}px`
  menu.style.top = `${r.bottom + 4 + m.height > innerHeight - 8 && r.top - 4 - m.height >= 8 ? r.top - 4 - m.height : r.bottom + 4}px`
}

function floating() {
  document.querySelectorAll('[data-menu]').forEach((b) => b.setAttribute('aria-expanded', String(b.dataset.menu === state.menu)))
  const anchor = state.menu && [...document.querySelectorAll('[data-menu]')].find((b) => b.dataset.menu === state.menu)
  const t = state.menuFor
  if (anchor && t && state.menu.startsWith('send:')) return sendMenu(anchor, t)
  if (!anchor || !t || !agentsOf(t).length) {
    state.menu = ''
    return layer.replaceChildren()
  }
  const menu = h(
    'div',
    { class: 'amenu', role: 'menu' },
    h('button', { class: 'aitem', role: 'menuitem', onclick: () => launch(t) }, spark(), T.launchNew),
    h('div', { class: 'asep' }),
    h('div', { class: 'ahead' }, T.resumeHead),
    agentsOf(t).map((a) =>
      h(
        'button',
        { class: `aitem${a.archived ? ' old' : ''}`, role: 'menuitem', onclick: () => ((state.menu = ''), send('resume', { agent: a.id }), floating()) },
        dot(a),
        h('span', { class: 'what' }, h('span', { class: 'aname' }, a.name), h('small', {}, [labelOf(a), a.at ? ago(a.at) : ''].filter(Boolean).join(' · '))),
      ),
    ),
  )
  layer.replaceChildren(menu)
  place(menu, anchor)
}

function openSend(e, t) {
  e.stopPropagation()
  const id = `send:${t.account}:${t.id}`
  state.menu = state.menu === id ? '' : id
  state.menuFor = t
  state.peers = null
  state.agentQuery = ''
  if (state.menu) send('peers', { account: t.account, id: t.id, board: t.board })
  floating()
}

function sendMenu(anchor, t) {
  const launched = new Set(agentsOf(t).map((a) => a.id))
  const peers = (state.peers || []).slice().sort((a, b) => launched.has(b.id) - launched.has(a.id))
  const none = h('p', { class: 'empty', hidden: true }, T.noAgentMatch)
  const filter = () => {
    const q = state.agentQuery.trim().toLowerCase()
    let n = 0
    layer.querySelectorAll('.aitem[data-name]').forEach((b) => {
      const ok = !q || b.dataset.name.includes(q)
      b.hidden = !ok
      n += ok
    })
    none.hidden = n > 0
  }
  const go = (a) => {
    state.menu = ''
    send('send', { agent: a.id, account: t.account, id: t.id, board: t.board })
    floating()
  }
  const input = h('input', { type: 'search', placeholder: T.searchAgent, value: state.agentQuery, spellcheck: 'false', oninput: (e) => ((state.agentQuery = e.target.value), filter()) })
  const menu = h(
    'div',
    { class: 'amenu send', role: 'menu' },
    input,
    state.agent && h('button', { class: 'aitem', role: 'menuitem', 'data-name': T.newAgent.toLowerCase(), onclick: () => launch(t) }, spark(), h('span', { class: 'what' }, h('span', { class: 'aname' }, T.newAgent), h('small', {}, T.newAgentHint))),
    state.peers === null
      ? spinner(null, true)
      : peers.map((a) => h('button', { class: 'aitem', role: 'menuitem', 'data-name': (a.name || '').toLowerCase(), onclick: () => go(a) }, dot(a), h('span', { class: 'what' }, h('span', { class: 'aname' }, a.name || '…'), h('small', {}, [labelOf(a), launched.has(a.id) && T.fromItem].filter(Boolean).join(' · '))))),
    none,
    h('p', { class: 'afoot' }, T.openOnly),
  )
  layer.replaceChildren(menu)
  filter()
  place(menu, anchor)
  input.focus()
}

function closeMenu() {
  if (!state.menu) return
  state.menu = ''
  floating()
}

addEventListener('click', (e) => {
  if (!e.target.closest('#layer')) closeMenu()
})
addEventListener('resize', closeMenu)

const bone = (width) => h('span', { class: 'bone', style: width ? `width:${width}%` : null })

function skeleton(box, board) {
  box.setAttribute('aria-busy', 'true')
  box.setAttribute('aria-label', T.loadingBoards)
  if (!board) {
    for (const n of [4, 3]) box.append(h('h3', {}, bone(18)), ...Array.from({ length: n }, (_, i) => h('div', { class: 'row' }, bone(10), bone(50 + ((i * 17) % 30)))))
    return
  }
  for (const n of [3, 5, 2, 4]) box.append(h('section', { class: 'skeleton' }, h('h4', {}, bone(35)), h('ul', {}, Array.from({ length: n }, (_, i) => h('li', { class: 'card' }, bone(30), bone(90), bone(55 + ((i * 23) % 35)))))))
}

function card(t) {
  return h(
    'li',
    { class: 'card' },
    h(
      'button',
      { class: 'open', title: t.name, onclick: () => openItem(t.account, t.id, t.name) },
      h('span', { class: 'meta' }, state.sources.length > 1 && h('span', { class: 'btag', title: t.boardName }, keyOf(t)), state.by === 'status' ? h('span', { class: 'grp' }, sdot(t.groupColor), t.group) : pill(t.status, t.color)),
      h('span', { class: 'name' }, t.name),
    ),
    h('span', { class: 'cfoot' }, agentButton(t, 'card'), t.subitems > 0 && h('span', { class: 'subs', title: T.subitems }, `↳ ${t.subitems}`), h('span', { class: 'assignee' }, faces(t.people, myName(t)))),
  )
}

function rail() {
  const all = state.data?.items ?? []
  const list = scope()
  const tally = (match) => list.filter(match).length
  const f = state.f
  const people = everyone(list)
  const listed = (n) => !f.people.length || f.people.includes(n)
  const check = (checked, onchange, ...label) => h('label', { class: 'opt' }, h('input', { type: 'checkbox', checked, onchange }), ...label)
  const section = (title, ...items) => h('section', {}, h('h3', {}, title), ...items)
  const by = (value, label) => h('button', { 'aria-pressed': String(state.by === value), onclick: () => ((state.by = value), (state.order = []), send('by', { by: value }), render()) }, label)
  const facet = (k, title, colors) =>
    section(
      title,
      [...new Set(list.map((t) => t[k]))].sort((a, b) => colors.findIndex((c) => c.name === a) - colors.findIndex((c) => c.name === b)).map((v) => check(!f.hidden[k].includes(v), () => ((f.hidden[k] = toggle(f.hidden[k], v)), render()), sdot(colors.find((c) => c.name === v)?.color), h('span', { class: 'label' }, v), h('small', {}, tally((t) => t[k] === v)))),
    )
  return h(
    'aside',
    { class: 'rail', 'aria-label': T.filters },
    section(T.by, h('span', { class: 'segments' }, by('status', T.byStatus), by('group', T.byGroup))),
    state.sources.length > 1 &&
      section(
        T.boardField,
        h('button', { class: 'opt', 'aria-pressed': String(!state.source), onclick: () => ((state.source = ''), (state.f = emptyFilters()), render()) }, T.allBoards, h('small', {}, all.length)),
        state.sources.map((s) =>
          h(
            'button',
            { class: 'opt', 'aria-pressed': String(state.source === sourceId(s)), onclick: () => ((state.source = sourceId(s)), (state.f = emptyFilters()), render()) },
            h('span', { class: 'label' }, s.name),
            many() && acct(s.account),
            h('small', {}, all.filter((t) => inSource(t, s)).length),
          ),
        ),
      ),
    section(T.show, check(f.mine, (e) => ((f.mine = e.target.checked), render()), T.mineOnly, h('small', {}, tally((t) => t.mine)))),
    facet('status', T.status, state.data?.columns ?? []),
    facet('group', T.group, state.data?.groups ?? []),
    people.length > 0 &&
      section(
        T.people,
        people.map((n) =>
          check(
            listed(n),
            () => {
              const next = toggle(f.people.length ? f.people : people, n)
              f.people = next.length === people.length ? [] : next
              render()
            },
            avatar(n),
            h('span', { class: 'label' }, n || T.unassigned),
            h('small', {}, tally((t) => (n ? t.people.includes(n) : !t.people.length))),
          ),
        ),
      ),
  )
}

function columns() {
  const box = h('div', { class: 'columns', id: 'list' })
  if (state.loading && !state.data) return skeleton(box, true), box
  const shown = visible()
  if (!shown.length) {
    box.className = 'nothing'
    box.append(h('p', { class: 'empty' }, state.data?.items.length ? T.noMatch : T.noItems), filtered() ? h('button', { onclick: reset }, T.reset) : '')
    return box
  }
  const hidden = state.by === 'group' ? state.f.hidden.group : state.f.hidden.status
  for (const c of columnsOf(shown, true).filter((c) => !hidden.includes(c.name)))
    box.append(h('section', { 'aria-label': c.name }, h('h4', { title: T.dragColumn, onpointerdown: (e) => drag(e, c.name) }, h('span', { class: 'mstatus' }, sdot(colorOf(c.name)), c.name), h('span', { class: 'count' }, c.items.length)), h('ul', {}, c.items.map(card))))
  return box
}

function boardsView() {
  if (state.tab === 'foryou') return forYouView()
  const board = state.layout === 'board'
  const redraw = () => {
    document.getElementById('list').replaceWith(board ? columns() : list())
    document.getElementById('tally')?.replaceWith(count())
  }
  const search = h('input', { placeholder: T.search, value: state.query, spellcheck: 'false', oninput: (e) => ((state.query = e.target.value), redraw()) })
  const chip = (label, pressed, onclick) => h('button', { class: 'chip', 'aria-pressed': String(pressed), onclick }, label)
  const sources = state.sources.length > 1 ? state.sources.map((s) => chip(s.name, state.source === sourceId(s), () => ((state.source = state.source === sourceId(s) ? '' : sourceId(s)), render()))) : []
  const count = () => {
    const total = scope().length
    if (state.loading && !state.data) return h('span', { class: 'tally', id: 'tally' })
    return h('span', { class: 'tally', id: 'tally' }, filtered() ? [`${T.shown(visible().length, total)} `, h('button', { class: 'reset', onclick: reset }, T.reset)] : T.count(total))
  }
  const layout = (value, label) => h('button', { 'aria-pressed': String(state.layout === value), onclick: () => ((state.layout = value), send('view', { view: value }), render()) }, label)
  return [
    h(
      'div',
      { class: 'bar' },
      tabs(),
      h('span', { class: 'segments', role: 'group', 'aria-label': T.view }, layout('list', T.list), layout('board', T.board)),
      h('button', { class: 'icon', title: T.refresh, 'aria-label': T.refresh, onclick: load }, h('span', { class: state.loading ? 'spin' : '' }, '↻')),
      h('button', { class: 'icon', title: T.settings, 'aria-label': T.settings, onclick: openSetup }, '⚙'),
    ),
    board
      ? h(
          'div',
          { class: 'split' },
          state.rail && rail(),
          h(
            'div',
            { class: 'main' },
            h(
              'div',
              { class: 'tools' },
              h(
                'button',
                { class: 'icon rail-toggle', title: state.rail ? T.hideFilters : T.showFilters, 'aria-label': state.rail ? T.hideFilters : T.showFilters, 'aria-pressed': String(state.rail), onclick: () => ((state.rail = !state.rail), send('rail', { on: state.rail }), render()) },
                h('span', { class: 'panes', 'aria-hidden': 'true' }),
                !state.rail && filtered() && h('span', { class: 'dot', 'aria-hidden': 'true' }),
              ),
              search,
              chip(T.mine, state.f.mine, () => ((state.f.mine = !state.f.mine), render())),
              h('span', { class: 'spacer' }),
              state.order.length > 0 && h('button', { class: 'reset', onclick: () => ((state.order = []), send('order', { order: [], by: state.by }), render()) }, T.mondayOrder),
              count(),
            ),
            (state.data?.errors ?? []).map((e) => h('p', { class: 'bad pad' }, e)),
            columns(),
          ),
        )
      : [h('div', { class: 'tools' }, search, chip(T.mine, state.f.mine, () => ((state.f.mine = !state.f.mine), render())), ...sources), list()],
  ]
}

function linkCard(account, l) {
  return h('button', { class: 'lcard', title: l.name, onclick: () => openItem(account, l.id, l.name) }, h('span', { class: 'lcard-top' }, l.column && h('span', {}, l.column), l.boardName && h('span', { class: 'key' }, l.boardName), l.status && pill(l.status, l.color)), h('span', { class: 'lcard-title' }, l.name))
}

const foldEach = (s) =>
  s
    .split('')
    .map((ch) => ch.normalize('NFD')[0].toLowerCase()[0])
    .join('')

function rich(text) {
  return h(
    'div',
    { class: 'rich' },
    text.split(/\n{2,}/).map((block) => {
      if (/^(- .*\n?)+$/.test(block)) return h('ul', {}, block.split('\n').map((l) => h('li', {}, inline(l.slice(2)))))
      const heading = block.match(/^#{1,6} (.*)$/)
      if (heading && !block.includes('\n')) return h('p', { class: 'heading' }, inline(heading[1]))
      return h('p', {}, block.split('\n').map((line, i) => [i ? h('br') : null, inline(line)]))
    }),
  )
}

function inline(line) {
  return line.split(/(\*\*[^*]+\*\*|`[^`]+`|@[A-Z][\w-]+(?: [A-Z][\w-]+)?)/).map((part, i) => {
    if (i % 2 === 0) return part
    if (part.startsWith('**')) return h('strong', {}, part.slice(2, -2))
    if (part.startsWith('`')) return h('code', {}, part.slice(1, -1))
    return h('span', { class: 'at' }, part)
  })
}

function mark(root, q) {
  const fq = foldEach(q)
  if (!fq) return
  for (const zone of root.querySelectorAll('.rich, .by')) {
    const walker = document.createTreeWalker(zone, NodeFilter.SHOW_TEXT)
    const nodes = []
    while (walker.nextNode()) nodes.push(walker.currentNode)
    for (const node of nodes) {
      const text = node.data
      const f = foldEach(text)
      let i = f.indexOf(fq)
      if (i < 0) continue
      const parts = []
      let last = 0
      for (; i >= 0; i = f.indexOf(fq, last)) {
        parts.push(text.slice(last, i), h('mark', {}, text.slice(i, i + fq.length)))
        last = i + fq.length
      }
      node.replaceWith(...parts, text.slice(last))
    }
  }
}

function thread(t) {
  const q = foldEach(state.updateQuery.trim())
  const has = (c) => !!q && foldEach(`${c.author}\n${c.body}`).includes(q)
  const shown = (q ? t.updates.filter((u) => has(u) || u.replies.some(has)) : t.updates).slice().sort((a, b) => a.at - b.at)
  if (state.newest) shown.reverse()
  const head = (c, small) => h('header', { class: 'cmt-head' }, h('span', { class: small ? 'who sm' : 'who' }, initials(c.author)), h('strong', { class: 'by' }, c.author), h('span', { class: 'when', title: stamp(c.at) }, when(c.at)))
  const text = (c) => {
    const long = c.body.length > 520 || c.body.split('\n').length > 8
    const open = state.openUpdates.has(c.id) || has(c)
    return [h('div', { class: `cmt-text${long && !open ? ' clamp' : ''}` }, rich(c.body)), long && !has(c) && h('button', { class: 'cmt-more', onclick: () => (state.openUpdates.has(c.id) ? state.openUpdates.delete(c.id) : state.openUpdates.add(c.id), refreshThread(t)) }, open ? T.showLess : T.showMore)]
  }
  const el = h(
    'div',
    { class: 'thread', id: 'thread' },
    q && !shown.length && h('p', { class: 'faint' }, T.noUpdateMatch),
    shown.map((u) => h('article', { class: 'cmt' }, head(u), text(u), u.replies.length > 0 && h('div', { class: 'cmt-replies' }, h('div', { class: 'cmt-count' }, T.replies(u.replies.length)), u.replies.map((r) => h('div', { class: 'cmt-reply' }, head(r, true), text(r)))))),
  )
  mark(el, state.updateQuery.trim())
  return el
}

function refreshThread(t) {
  document.getElementById('thread')?.replaceWith(thread(t))
}

function itemView() {
  const t = state.item
  const back = h('button', { class: 'icon', title: T.back, 'aria-label': T.back, onclick: () => ((state.view = PAGE ? 'inbox' : 'boards'), (state.error = ''), (state.note = ''), render()) }, '←')
  if (t.loading || t.failed) return [h('div', { class: 'bar' }, back, h('h2', {}, t.name || t.id)), h('div', { class: 'body' }, state.error ? h('p', { class: 'bad' }, state.error) : spinner(T.loadingItem(t.name || t.id)))]
  const fact = (k, v, wide) => v && (!Array.isArray(v) || v.length) && h('div', { class: `fact${wide ? ' wide' : ''}` }, h('span', {}, k), h('div', {}, v))
  const who = (name) => [avatar(name, name === myName(t)), h('span', { class: 'ell', title: name }, name)]
  const extra = t.columns.map((c) => fact(c.title, c.text, true))
  const facts = [
    fact(T.status, pill(t.status, t.color), true),
    fact(T.people, t.people.length ? t.people.map((p) => h('span', { class: 'person' }, who(p))) : T.unassigned, true),
    fact(T.group, h('span', { class: 'grp' }, sdot(t.groupColor), t.group)),
    fact(T.updated, h('span', { title: stamp(t.updated) }, when(t.updated))),
    fact(T.creator, t.creator && who(t.creator)),
    fact(T.account, acct(t.account, true)),
    state.allFields && extra,
  ]
  const act = (kind) => {
    state.busy = kind
    state.note = kind === 'brief' ? T.briefing : ''
    state.error = ''
    send(kind, { account: t.account, id: t.id })
    render()
  }
  const search = h('span', { class: 'find' }, h('input', { type: 'search', placeholder: T.searchUpdates, value: state.updateQuery, oninput: (e) => ((state.updateQuery = e.target.value), refreshThread(t)) }))
  const sort = (newest, label) => h('button', { 'aria-pressed': String(state.newest === newest), onclick: () => ((state.newest = newest), render()) }, label)
  const main = h(
    'div',
    { class: 'main' },
    t.description && h('section', {}, h('h3', {}, T.description), rich(t.description)),
    t.files.length > 0 &&
      h(
        'section',
        {},
        h('h3', {}, T.files, h('small', {}, t.files.length)),
        h(
          'div',
          { class: 'files' },
          t.files.map((f) =>
            h(
              'button',
              { class: 'file', title: `${f.name} · ${Math.max(1, Math.round(f.size / 1024))} KB`, disabled: !!state.busy, onclick: () => ((state.busy = `open:${f.id}`), (state.error = ''), send('open', { account: t.account, id: f.id }), render()) },
              h('div', { class: 'thumb', style: state.thumbs[f.id] ? `background-image:url("${state.thumbs[f.id]}")` : '' }, state.thumbs[f.id] ? '' : f.ext.slice(0, 4)),
              h('span', {}, state.busy === `open:${f.id}` ? T.opening : f.name),
            ),
          ),
        ),
      ),
    h('section', {}, h('h3', {}, T.updates, h('small', {}, t.updates.length)), t.updates.length ? [h('div', { class: 'tools flat' }, search, h('span', { class: 'segments' }, sort(true, T.newest), sort(false, T.oldest))), thread(t)] : h('p', { class: 'faint' }, T.noUpdate)),
  )
  const side = h(
    'aside',
    { class: 'side' },
    h('div', { class: 'fact-grid' }, facts),
    extra.length > 0 && h('button', { class: 'more-fields', onclick: () => ((state.allFields = !state.allFields), render()) }, state.allFields ? T.fewerFields : T.moreFields(extra.length)),
    t.subitems.length > 0 && h('section', {}, h('h3', {}, T.subitems, h('small', {}, t.subitems.length)), h('div', { class: 'lcards' }, t.subitems.map((s) => linkCard(t.account, s)))),
    t.linked.length > 0 && h('section', {}, h('h3', {}, T.linked, h('small', {}, t.linked.length)), h('div', { class: 'lcards' }, t.linked.map((l) => linkCard(t.account, l)))),
  )
  return [
    h('div', { class: 'bar' }, back, h('h2', {}, t.boardName), h('a', { class: 'icon out', href: t.url, title: T.openInMonday, 'aria-label': T.openInMonday }, '↗')),
    h(
      'div',
      { class: 'body ticket' },
      h('div', { class: 'meta' }, h('span', { class: 'jk' }, t.boardName), h('span', { class: 'grp' }, sdot(t.groupColor), t.group), h('span', { class: 'key' }, `#${t.id}`)),
      h('h2', {}, t.name),
      PAGE && !t.folder
        ? h('p', { class: 'faint' }, T.pageNoSend)
        : h(
            'div',
            { class: 'actions' },
            h(
              'span',
              { class: 'sbtn' },
              state.agent
                ? h('button', { class: 'primary', disabled: !!state.busy, title: T.sendHereHint, onclick: () => act('insert') }, T.sendHere)
                : h('button', { class: 'primary', disabled: !!state.busy, title: T.newAgentHint, onclick: () => launch(t) }, state.busy === `launch:${t.id}` ? h('span', { class: 'spin' }, '↻') : null, T.newAgent),
              h('button', { class: 'primary caret', 'data-menu': `send:${t.account}:${t.id}`, 'aria-haspopup': 'menu', 'aria-expanded': 'false', 'aria-label': T.chooseAgent, title: T.chooseAgent, disabled: !!state.busy, onclick: (e) => openSend(e, t) }, chevron()),
            ),
            !PAGE && h('button', { disabled: !!state.busy, title: T.briefHint, onclick: () => act('brief') }, state.busy === 'brief' ? h('span', { class: 'spin' }, '↻') : null, T.brief),
          ),
      state.note && h('p', { class: 'note' }, state.note),
      state.error && h('p', { class: 'bad' }, state.error),
      h('div', { class: 'whole' }, main, side),
    ),
  ]
}

function pickers() {
  const chosen = (account, board) => state.chosen.some((s) => s.account === account && s.board === board)
  const pick = (account, b) => {
    state.chosen = chosen(account, b.id) ? state.chosen.filter((s) => !(s.account === account && s.board === b.id)) : [...state.chosen, { account, board: b.id, name: b.name }]
    render()
  }
  const q = state.filter.trim().toLowerCase()
  const out = []
  for (const a of state.accounts) {
    out.push(h('h3', { class: 'site' }, h('b', {}, a.org), h('span', {}, `${a.user} · ${a.slug}.monday.com`)))
    const found = state.boards[a.id]
    if (!found) {
      out.push(spinner(null, true))
      continue
    }
    if (!found.length) out.push(h('p', { class: 'empty' }, T.noBoards))
    const score = (b) => (chosen(a.id, b.id) ? 1e9 : 0) + (state.mentions[b.id] ?? 0)
    const sorted = found.filter((b) => !q || `${b.name} ${b.workspace}`.toLowerCase().includes(q)).sort((x, y) => score(y) - score(x) || x.name.localeCompare(y.name))
    if (sorted.length)
      out.push(
        h(
          'div',
          { class: 'pickbox' },
          sorted.slice(0, 200).map((b) =>
            h(
              'label',
              { class: 'pickrow' },
              h('span', { class: 'txt' }, h('span', { class: 'lbl' }, b.name), h('span', { class: 'help' }, b.workspace, state.mentions[b.id] ? ` · ${T.mentions(state.mentions[b.id])}` : '')),
              h('input', { type: 'checkbox', class: 'sw', role: 'switch', checked: chosen(a.id, b.id), onchange: () => pick(a.id, b) }),
            ),
          ),
        ),
      )
  }
  return out
}

function filterInput(selector) {
  return h('input', {
    placeholder: T.filter,
    value: state.filter,
    spellcheck: 'false',
    oninput: (e) => {
      state.filter = e.target.value
      render()
      const input = document.querySelector(selector)
      input.focus()
      input.setSelectionRange(input.value.length, input.value.length)
    },
  })
}

function setupView() {
  return [
    bar(T.setup),
    h('div', { class: 'tools' }, filterInput('.tools input')),
    h('div', { class: 'body', id: 'picks' }, h('p', { class: 'note' }, T.setupHint), pickers()),
    h(
      'div',
      { class: 'foot' },
      h('button', { class: 'hide', onclick: () => send('hide') }, T.hide),
      h('button', { onclick: () => ((state.view = state.sources.length ? 'boards' : 'welcome'), render()) }, T.cancel),
      h('button', { class: 'primary', disabled: !state.chosen.length, onclick: () => send('sources', { sources: state.chosen }) }, T.save),
    ),
  ]
}

function render() {
  keep()
  remember()
  const app = document.getElementById('app')
  const focused = document.activeElement
  const fields = () => app.querySelectorAll('input:not([type=checkbox]), textarea')
  const at = [...fields()].indexOf(focused)
  const views = { loading: () => [h('div', { class: 'body' }, spinner())], welcome, noAccount, boards: boardsView, item: itemView, setup: setupView, inbox: inboxView }
  app.className = state.view === 'boards' && state.tab === 'boards' && state.layout === 'board' ? 'is-board' : ''
  app.replaceChildren(...views[state.view]().flat(Infinity).filter(Boolean))
  floating()
  if (at >= 0 && state.view !== 'setup') {
    const input = fields()[at]
    if (input) {
      input.focus()
      input.setSelectionRange(input.value.length, input.value.length)
    }
  }
}

addEventListener('keydown', (e) => {
  if (e.key === 'Escape') closeMenu()
  if (e.key !== '/' || e.target.closest('input, textarea') || state.view !== 'boards') return
  e.preventDefault()
  document.querySelector('.tools input')?.focus()
})

render()
send('ready')
