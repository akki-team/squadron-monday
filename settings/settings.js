const fr = (navigator.language || '').toLowerCase().startsWith('fr')
const T = fr
  ? {
      search: 'Chercher un tableau monday ou un projet Squadron…',
      withMonday: 'Projets avec monday',
      withMondaySub: (n) => `${n} · seuls ceux-ci affichent le bouton monday`,
      without: 'Sans monday',
      withoutSub: (n) => `${n} projet${n > 1 ? 's' : ''} · pas de bouton monday`,
      addMonday: 'Ajouter monday',
      addBoard: 'Ajouter un tableau monday…',
      showIn: 'L’afficher dans un projet ou un groupe…',
      addAll: (n) => `Tout ajouter (${n})`,
      remove: (x) => `Retirer ${x}`,
      noBoardYet: 'Aucun tableau monday pour l’instant : le bouton monday reste masqué ici.',
      hiddenHere: 'Bouton monday masqué',
      show: 'Afficher',
      boardsFound: 'Tableaux monday',
      boardsFoundSub: (n) => `${n} trouvé${n > 1 ? 's' : ''} · choisissez où chacun s’affiche`,
      squadronFound: 'Projets Squadron',
      squadronFoundSub: (n) => `${n} trouvé${n > 1 ? 's' : ''}`,
      inProjects: (n) => (n ? `Dans ${n} projet${n > 1 ? 's' : ''}` : 'Dans aucun projet'),
      more: (n) => `${n} autre${n > 1 ? 's' : ''} tableau${n > 1 ? 'x' : ''} monday`,
      noMatch: 'Aucun résultat.',
      loading: 'Chargement des tableaux monday…',
      hint: 'Les tableaux dont les éléments sont cités dans les commits et les branches d’un projet viennent en premier.',
      shown: (n, all) => `Bouton monday dans ${n} projet${n > 1 ? 's' : ''} sur ${all}`,
      event: 'Option',
      override: 'Surcharger',
      value: 'Valeur',
      overrideHint: 'Remplacer l’option générale pour ce projet',
      same: 'Comme les options générales',
      changed: (n) => `${n} surcharge${n > 1 ? 's' : ''}`,
      general: (on) => `${on ? 'Activé' : 'Désactivé'} · général`,
      place: 'Activé · Où elle s’affiche',
      placeOff: 'Désactivé pour ce projet',
      on: 'Activé',
      off: 'Désactivé',
      noProject: 'Aucun projet Squadron.',
      mentions: (n) => `${n} mention${n > 1 ? 's' : ''}`,
      sites: 'Comptes à surveiller',
      sitesHint: 'Squadron lit les notifications monday des comptes activés.',
      noSite: 'Ajoutez un compte monday plus haut.',
      labels: { assigned: 'Assigné à moi', comments: 'Updates', mentions: 'Mentions', status: 'Changements de statut', others: 'Autres notifications', overview: 'Afficher dans la vue d’ensemble', notify: 'Notification système' },
    }
  : {
      search: 'Find a monday board or a Squadron project…',
      withMonday: 'Projects with monday',
      withMondaySub: (n) => `${n} · only these show the monday button`,
      without: 'Without monday',
      withoutSub: (n) => `${n} project${n > 1 ? 's' : ''} · no monday button`,
      addMonday: 'Add monday',
      addBoard: 'Add a monday board…',
      showIn: 'Show it in a project or a group…',
      addAll: (n) => `Add all ${n}`,
      remove: (x) => `Remove ${x}`,
      noBoardYet: 'No monday board yet: the monday button stays hidden here.',
      hiddenHere: 'monday button hidden',
      show: 'Show',
      boardsFound: 'monday boards',
      boardsFoundSub: (n) => `${n} found · choose where each one shows`,
      squadronFound: 'Squadron projects',
      squadronFoundSub: (n) => `${n} found`,
      inProjects: (n) => (n ? `In ${n} project${n > 1 ? 's' : ''}` : 'In no project'),
      more: (n) => `${n} more monday board${n > 1 ? 's' : ''}`,
      noMatch: 'No match.',
      loading: 'Loading monday boards…',
      hint: 'Boards whose items are named in the commits and branches of a project come first.',
      shown: (n, all) => `monday button in ${n} of ${all} projects`,
      event: 'Option',
      override: 'Override',
      value: 'Value',
      overrideHint: 'Replace the general option for this project',
      same: 'Same as general',
      changed: (n) => `${n} override${n > 1 ? 's' : ''}`,
      general: (on) => `${on ? 'On' : 'Off'} · general`,
      place: 'On · Where it shows',
      placeOff: 'Off for this project',
      on: 'On',
      off: 'Off',
      noProject: 'No Squadron project.',
      mentions: (n) => `${n} mention${n > 1 ? 's' : ''}`,
      sites: 'Accounts to watch',
      sitesHint: 'Squadron reads the monday notifications of the accounts switched on.',
      noSite: 'Add a monday account above.',
      labels: { assigned: 'Assigned to me', comments: 'Updates', mentions: 'Mentions', status: 'Status changes', others: 'Other notifications', overview: 'Show in the Overview', notify: 'System notification' },
    }

const IDS = ['assigned', 'comments', 'mentions', 'status', 'others', 'overview', 'notify']
const PLACES = ['overview', 'notify']
const DEFAULTS = { assigned: true, comments: true, mentions: true, status: true, others: true }
const state = { projects: [], sites: [], options: {}, hidden: [], boards: {}, mentions: {}, error: '', loaded: false }
const ui = { s: '', open: null, q: '', more: false, opened: new Set(), fold: false, pinned: new Set(), focus: null }

function h(tag, props = {}, ...children) {
  const el = document.createElement(tag)
  for (const [k, v] of Object.entries(props)) {
    if (v === undefined || v === null || v === false) continue
    if (k.startsWith('on')) el.addEventListener(k.slice(2), v)
    else if (k === 'class') el.className = v
    else if (k === 'checked' || k === 'value') el[k] = v
    else if (k === 'style') el.style.cssText = v
    else el.setAttribute(k, v === true ? '' : v)
  }
  for (const c of children.flat(Infinity)) if (c !== null && c !== undefined && c !== false) el.append(c instanceof Node ? c : String(c))
  return el
}

const svg = (d, size = 12) => {
  const el = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  el.setAttribute('width', size)
  el.setAttribute('height', size)
  el.setAttribute('viewBox', '0 0 12 12')
  el.innerHTML = d
  return el
}
const X = () => svg('<path d="M3 3l6 6M9 3l-6 6" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>')
const PLUS = () => svg('<path d="M6 2v8M2 6h8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>')
const CHEV = (open) => svg(`<path d="M4.5 2.5L8 6l-3.5 3.5" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round" transform="rotate(${open ? 90 : 0} 6 6)"/>`)
const SEARCH = () => svg('<circle cx="5.2" cy="5.2" r="3.6" stroke="currentColor" stroke-width="1.3" fill="none"/><path d="M8 8l2.8 2.8" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>', 13)

const has = (s, ...xs) => xs.join(' ').toLowerCase().includes(s.toLowerCase())
const hl = (text, s) => {
  const i = s ? text.toLowerCase().indexOf(s.toLowerCase()) : -1
  return i < 0 ? text : [text.slice(0, i), h('mark', {}, text.slice(i, i + s.length)), text.slice(i + s.length)]
}
const home = (path) => path.replace(/\/+$/, '').replace(/^\/(home|Users)\/[^/]+/, '~')
const dirOf = (folder) => folder.replace(/\/+$/, '').replace(/\/[^/]+$/, '')
const colorOf = (p) => (/^#[0-9a-f]{6}$/i.test(p.color || '') ? p.color : '')
const dot = (p) => h('span', { class: 'dot', style: colorOf(p) ? `background:${colorOf(p)}` : null })
const orgOf = (id) => state.sites.find((s) => s.id === id)?.org || ''
const same = (a, b) => a.account === b.account && a.board === b.board
const linked = (p) => p.sources.length > 0
const hidden = (p) => state.hidden.includes(p.folder)
const workspaceOf = (x) => (state.boards[x.account] || []).find((b) => b.id === x.board)?.workspace || ''

function setSources(p, sources) {
  p.sources = sources
  squadron.send({ type: 'sources', folder: p.folder, sources })
  render()
}

function setOverride(p, id, value) {
  if (value === null) delete p.overrides[id]
  else p.overrides[id] = value
  squadron.send({ type: 'override', folder: p.folder, option: id, value })
  render()
}

const general = (id) => (typeof state.options[id] === 'boolean' ? state.options[id] : DEFAULTS[id])

function place(p, id) {
  const on = p.overrides[id] !== false
  return h(
    'div',
    { class: `ovr${on ? '' : ' set'}` },
    h('span', { class: 'lbl' }, T.labels[id]),
    h('span', { class: 'cell' }),
    h('span', { class: 'val' }, h('input', { type: 'checkbox', class: 'sw', role: 'switch', checked: on, 'aria-label': T.labels[id], onchange: (e) => setOverride(p, id, e.target.checked ? null : false) }), h('small', {}, on ? T.place : T.placeOff)),
  )
}

function optionRow(p, id) {
  if (PLACES.includes(id)) return place(p, id)
  const set = id in p.overrides
  const on = set ? p.overrides[id] : general(id)
  return h(
    'div',
    { class: `ovr${set ? ' set' : ''}` },
    h('span', { class: 'lbl' }, T.labels[id]),
    h('span', { class: 'cell' }, h('input', { type: 'checkbox', class: 'chk', checked: set, title: T.overrideHint, 'aria-label': `${T.override} · ${T.labels[id]}`, onchange: (e) => setOverride(p, id, e.target.checked ? general(id) : null) })),
    h('span', { class: 'val' }, h('input', { type: 'checkbox', class: 'sw', role: 'switch', checked: on, 'aria-label': T.labels[id], onchange: (e) => setOverride(p, id, e.target.checked) }), h('small', {}, set ? (on ? T.on : T.off) : T.general(on))),
  )
}

function combo(key, placeholder, groups, onOpen) {
  const open = ui.open === key
  const input = h('input', {
    class: 'field',
    type: 'search',
    placeholder,
    spellcheck: 'false',
    value: open ? ui.q : '',
    'data-focus': key,
    onfocus: () => {
      if (ui.open === key) return
      ui.open = key
      ui.q = ''
      ui.focus = key
      onOpen?.()
      render()
    },
    oninput: (e) => ((ui.q = e.target.value), (ui.focus = key), render()),
    onkeydown: (e) => e.key === 'Escape' && e.target.blur(),
    onblur: () =>
      setTimeout(() => {
        if (ui.open === key && document.activeElement?.dataset.focus !== key) {
          ui.open = null
          ui.q = ''
          render()
        }
      }, 0),
  })
  if (!open) return h('div', { class: 'combo' }, input)
  const list = groups(ui.q.trim()).filter((g) => g.loading || g.items.length)
  const pick = (fn) => (e) => {
    e.preventDefault()
    fn()
    ui.q = ''
    ui.focus = key
    render()
  }
  return h(
    'div',
    { class: 'combo' },
    input,
    h(
      'div',
      { class: 'drop', onmousedown: (e) => e.preventDefault() },
      list.length
        ? list.map((g) => [
            h('div', { class: 'ghd' }, h('b', {}, g.title), h('code', {}, g.sub || ''), g.all && g.items.length > 1 && h('button', { class: 'small', onmousedown: pick(g.all) }, PLUS(), T.addAll(g.items.length))),
            g.loading ? h('p', { class: 'meta pad' }, T.loading) : g.items.map((i) => h('button', { class: 'opt', onmousedown: pick(i.add) }, i.lead, h('span', { class: 'oname' }, i.label), i.tail)),
          ])
        : h('p', { class: 'meta pad' }, T.noMatch),
    ),
  )
}

function boardGroups(p) {
  return (q) =>
    state.sites.map((s) => {
      const found = state.boards[s.id]
      const counts = state.mentions[p.folder] || {}
      const items = (found || [])
        .filter((b) => !p.sources.some((x) => same(x, { account: s.id, board: b.id })) && (!q || has(q, b.name, b.workspace)))
        .sort((x, y) => (counts[y.id] || 0) - (counts[x.id] || 0) || x.name.localeCompare(y.name))
        .slice(0, 100)
        .map((b) => ({
          label: b.name,
          tail: h('small', {}, [b.workspace, counts[b.id] && T.mentions(counts[b.id])].filter(Boolean).join(' · ')),
          add: () => setSources(p, [...p.sources, { account: s.id, board: b.id, name: b.name }]),
        }))
      return { title: `${s.org} · ${s.user}`, loading: !found, items }
    })
}

function projectGroups(b) {
  return (q) => {
    const left = state.projects.filter((p) => !p.sources.some((x) => same(x, b)) && (!q || has(q, p.name, p.folder)))
    return [...new Set(left.map((p) => dirOf(p.folder)))].map((d) => {
      const inDir = left.filter((p) => dirOf(p.folder) === d)
      return {
        title: d.split('/').pop(),
        sub: home(d),
        all: () => inDir.forEach((p) => setSources(p, [...p.sources, { ...b }])),
        items: inDir.map((p) => ({ label: p.name, lead: dot(p), add: () => setSources(p, [...p.sources, { ...b }]) })),
      }
    })
  }
}

function projectRow(p, s) {
  const n = Object.keys(p.overrides).length
  const open = ui.opened.has(p.folder)
  const toggle = () => (open ? ui.opened.delete(p.folder) : ui.opened.add(p.folder), render())
  return h(
    'div',
    { class: 'item' },
    h(
      'div',
      { class: 'jrow' },
      h('span', { class: 'what' }, h('strong', {}, dot(p), h('span', {}, hl(p.name, s))), h('small', { class: 'mono' }, home(p.folder))),
      linked(p) && hidden(p) && [h('span', { class: 'state' }, T.hiddenHere), h('button', { onclick: () => squadron.send({ type: 'show', folder: p.folder }) }, T.show)],
      h('button', { class: `ghost${n ? ' changed' : ''}`, 'aria-expanded': String(open), onclick: toggle }, n ? T.changed(n) : T.same, CHEV(open)),
    ),
    open && h('div', { class: 'ov' }, h('div', { class: 'ovh' }, h('span', {}, T.event), h('span', {}, T.override), h('span', {}, T.value)), IDS.map((id) => optionRow(p, id))),
    h(
      'div',
      { class: 'picker' },
      p.sources.length
        ? h(
            'div',
            { class: 'chips' },
            p.sources.map((x) =>
              h(
                'span',
                { class: `chip${s && has(s, x.name) ? ' hit' : ''}`, title: [orgOf(x.account), workspaceOf(x)].filter(Boolean).join(' · ') },
                x.name,
                h('small', {}, orgOf(x.account)),
                h('button', { class: 'icon', title: T.remove(x.name), 'aria-label': T.remove(x.name), onclick: () => setSources(p, p.sources.filter((y) => !same(x, y))) }, X()),
              ),
            ),
          )
        : h('p', { class: 'meta' }, T.noBoardYet),
      combo(`p:${p.folder}`, T.addBoard, boardGroups(p), () => state.mentions[p.folder] || squadron.send({ type: 'mentions', folder: p.folder })),
    ),
  )
}

function looseRow(p, s) {
  return h(
    'div',
    { class: 'lrow' },
    dot(p),
    h('span', { class: 'nm' }, hl(p.name, s)),
    h('code', {}, home(p.folder)),
    h('button', { onclick: () => (ui.pinned.add(p.folder), (ui.s = ''), (ui.focus = `p:${p.folder}`), render()) }, PLUS(), T.addMonday),
  )
}

function boardRow(b, s) {
  const ps = state.projects.filter((p) => p.sources.some((x) => same(x, b)))
  const remove = (p) => setSources(p, p.sources.filter((x) => !same(x, b)))
  return h(
    'div',
    { class: 'item' },
    h('div', { class: 'jrow' }, h('span', { class: 'what' }, h('strong', {}, h('span', {}, hl(b.name, s))), h('small', {}, [orgOf(b.account), b.workspace].filter(Boolean).join(' · '))), h('span', { class: 'state' }, T.inProjects(ps.length))),
    h(
      'div',
      { class: 'picker' },
      ps.length > 0 && h('div', { class: 'chips' }, ps.map((p) => h('span', { class: 'chip', title: home(p.folder) }, dot(p), p.name, h('button', { class: 'icon', title: T.remove(p.name), 'aria-label': T.remove(p.name), onclick: () => remove(p) }, X())))),
      combo(`b:${b.account}|${b.board}`, T.showIn, projectGroups({ account: b.account, board: b.board, name: b.name })),
    ),
  )
}

function linksView() {
  const s = ui.s.trim()
  const withMonday = state.projects.filter((p) => linked(p) || ui.pinned.has(p.folder))
  const without = state.projects.filter((p) => !withMonday.includes(p))
  if (!s) {
    return [
      h('h4', {}, T.withMonday, h('small', {}, T.withMondaySub(withMonday.filter(linked).length))),
      withMonday.length > 0 && h('div', { class: 'box' }, withMonday.map((p) => projectRow(p, ''))),
      without.length > 0 &&
        h(
          'div',
          { class: 'box fold-box' },
          h(
            'div',
            { class: 'fold-head' },
            h('button', { class: 'fold', 'aria-expanded': String(ui.fold), onclick: () => ((ui.fold = !ui.fold), render()) }, CHEV(ui.fold), T.without, h('span', { class: 'n' }, T.withoutSub(without.length))),
          ),
          ui.fold && without.map((p) => looseRow(p, '')),
        ),
    ]
  }
  const hits = state.sites
    .flatMap((site) => (state.boards[site.id] || []).filter((b) => has(s, b.name, b.workspace)).map((b) => ({ account: site.id, board: b.id, name: b.name, workspace: b.workspace })))
    .map((b) => ({ ...b, n: state.projects.filter((p) => p.sources.some((x) => same(x, b))).length }))
    .sort((x, y) => y.n - x.n || x.name.localeCompare(y.name))
  const cut = ui.more ? hits.slice(0, 100) : hits.slice(0, 3)
  const rows = withMonday.filter((p) => has(s, p.name, home(p.folder)) || p.sources.some((x) => has(s, x.name)))
  const loose = without.filter((p) => has(s, p.name, home(p.folder)))
  return [
    h('h4', {}, T.boardsFound, h('small', {}, T.boardsFoundSub(hits.length))),
    hits.length ? h('div', { class: 'box' }, cut.map((b) => boardRow(b, s)), hits.length > cut.length && !ui.more && h('button', { class: 'fold', onclick: () => ((ui.more = true), render()) }, CHEV(false), T.more(hits.length - cut.length))) : h('p', { class: 'meta empty' }, T.noMatch),
    rows.length + loose.length > 0 && h('h4', { class: 'gap' }, T.squadronFound, h('small', {}, T.squadronFoundSub(rows.length + loose.length))),
    rows.length > 0 && h('div', { class: 'box' }, rows.map((p) => projectRow(p, s))),
    loose.length > 0 && h('div', { class: 'box fold-box' }, loose.map((p) => looseRow(p, s))),
  ]
}

function render() {
  if (!state.loaded) return
  const visible = state.projects.filter((p) => linked(p) && !hidden(p))
  document.getElementById('app').replaceChildren(
    ...[
      h(
        'label',
        { class: 'search' },
        SEARCH(),
        h('input', {
          class: 'field',
          type: 'search',
          placeholder: T.search,
          spellcheck: 'false',
          value: ui.s,
          'data-focus': 'search',
          oninput: (e) => ((ui.s = e.target.value), (ui.more = false), (ui.open = null), (ui.focus = 'search'), render()),
        }),
      ),
      state.projects.length ? linksView() : h('p', { class: 'meta empty' }, T.noProject),
      state.error && h('p', { class: 'bad' }, state.error),
      h('p', { class: 'hint' }, T.hint),
      h('h4', {}, T.sites),
      h(
        'div',
        { class: 'box' },
        state.sites.length
          ? state.sites.map((s) => h('label', { class: 'site' }, h('span', { class: 'what' }, h('strong', {}, s.org), h('small', {}, `${s.user} · ${s.slug}.monday.com`)), h('input', { type: 'checkbox', class: 'sw', role: 'switch', checked: s.on, onchange: (e) => ((s.on = e.target.checked), squadron.send({ type: 'account', id: s.id, on: s.on })) })))
          : h('p', { class: 'empty' }, T.noSite),
      ),
      h('p', { class: 'hint' }, T.sitesHint),
      state.projects.length > 0 && h('div', { class: 'shown' }, h('b', {}, T.shown(visible.length, state.projects.length)), visible.map((p) => h('span', { class: 'mini' }, dot(p), p.name))),
    ]
      .flat(Infinity)
      .filter(Boolean),
  )
  const focus = ui.focus && document.querySelector(`[data-focus="${CSS.escape(ui.focus)}"]`)
  ui.focus = null
  if (focus) {
    focus.focus()
    focus.setSelectionRange?.(focus.value.length, focus.value.length)
  }
}

squadron.on((msg) => {
  if (ui.open) ui.focus = ui.open
  if (msg?.type === 'boards') {
    state.boards[msg.account] = msg.boards
    return render()
  }
  if (msg?.type === 'mentions') {
    state.mentions[msg.folder] = msg.mentions || {}
    return render()
  }
  if (msg?.type === 'error') {
    if (msg.for === 'boards') state.boards[msg.account] = []
    state.error = msg.message
    return render()
  }
  if (msg?.type !== 'settings') return
  const first = !state.loaded
  state.projects = msg.projects.map((p) => ({ ...p, overrides: { ...p.overrides } }))
  state.sites = msg.accounts
  state.hidden = msg.hidden || []
  state.error = ''
  state.loaded = true
  for (const f of ui.pinned) if (state.projects.find((p) => p.folder === f && linked(p))) ui.pinned.delete(f)
  if (first) for (const s of state.sites) squadron.send({ type: 'boards', account: s.id, folder: '' })
  render()
})

squadron.options((values) => {
  state.options = values || {}
  render()
})

squadron.send({ type: 'ready' })
