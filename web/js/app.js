import { api } from './api.js';
import { setState, state } from './state.js';
import { navigate, registerRoute, resolveRoute, setNotFound } from './router.js';
import { avatarHtml, escapeHtml, genderBadge, toast } from './components/ui.js';
import { renderAuthView } from './views/auth.js';
import { renderFeedView } from './views/feed.js';
import { renderDirectoryView } from './views/directory.js';
import { renderMapView } from './views/map.js';
import { renderProfileView } from './views/profile.js';
import { renderNetworkView } from './views/network.js';
import { renderOpportunitiesView } from './views/opportunities.js';
import { renderCommunityView } from './views/community.js';
import { renderPrivacyPolicyView } from './views/privacy-policy.js';

const topbarEl = document.getElementById('topbar');
const rootEl = document.getElementById('app-root');

const ICONS = {
  feed: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z"/></svg>',
  directory: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>',
  map: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 21s-6-5.33-6-10a6 6 0 1 1 12 0c0 4.67-6 10-6 10z"/><circle cx="12" cy="11" r="2.2"/></svg>',
  network: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M22 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/></svg>',
  opportunities: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="7" width="18" height="13" rx="2"/><path d="M8 7V5a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/></svg>',
  community: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></svg>',
  profile: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="8" r="4"/><path d="M4 20a8 8 0 0 1 16 0"/></svg>',
  logout: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><polyline points="16 17 21 12 16 7"/><line x1="21" y1="12" x2="9" y2="12"/></svg>',
  menu: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><line x1="3" y1="6" x2="21" y2="6"/><line x1="3" y1="12" x2="21" y2="12"/><line x1="3" y1="18" x2="21" y2="18"/></svg>',
};

function renderTopbar() {
  const existingBottomNav = document.getElementById('mobile-bottom-nav');
  if (existingBottomNav) existingBottomNav.remove();

  if (!state.user) {
    topbarEl.innerHTML = `
      <div class="topbar-inner">
        <a href="/" class="brand"><img src="/assets/logo-al-yusro.png" alt="Logo Alumni AL Yusro" class="brand-logo" /><span>Alumni AL Yusro</span></a>
        <a href="/privacy-policy" data-public-nav="/privacy-policy" class="nav-link">Kebijakan Privasi</a>
      </div>
    `;
    topbarEl.querySelector('[data-public-nav]')?.addEventListener('click', (e) => {
      e.preventDefault();
      window.history.pushState({}, '', '/privacy-policy');
      boot();
    });
    return;
  }

  const path = window.location.pathname;
  const navItems = [
    { href: '/', label: 'Linimasa', shortLabel: 'Beranda', icon: ICONS.feed },
    { href: '/directory', label: 'Direktori & Lembaga', shortLabel: 'Direktori', icon: ICONS.directory },
    { href: '/map', label: 'Sebaran Alumni', shortLabel: 'Sebaran', icon: ICONS.map },
    { href: '/network', label: 'Koneksi & Mentorship', shortLabel: 'Jejaring', icon: ICONS.network },
    { href: '/opportunities', label: 'Lowongan & Agenda', shortLabel: 'Agenda', icon: ICONS.opportunities },
    { href: '/community', label: 'Forum & Kabar Ma\'had', shortLabel: 'Forum', icon: ICONS.community },
    { href: '/profile', label: 'Profil Saya', shortLabel: 'Profil', icon: ICONS.profile },
  ];

  topbarEl.innerHTML = `
    <div class="topbar-inner">
      <a href="/" class="brand" data-nav="/">
        <img src="/assets/logo-al-yusro.png" alt="Logo Alumni AL Yusro" class="brand-logo" /><span>Alumni AL Yusro</span>
      </a>
      <button class="hamburger-btn" id="hamburger-btn" aria-label="Menu" aria-expanded="false">${ICONS.menu}</button>
      <nav class="nav-links" id="main-nav">
        ${navItems
          .map(
            (n) =>
              `<a href="${n.href}" data-nav="${n.href}" class="nav-link ${path === n.href ? 'active' : ''}">${n.icon}<span>${n.label}</span></a>`,
          )
          .join('')}
        <button id="logout-btn" class="nav-link">${ICONS.logout}<span>Keluar</span></button>
      </nav>
    </div>
  `;

  const bottomItems = [navItems[0], navItems[1], navItems[2], navItems[3], navItems[6]];
  const bottomNav = document.createElement('nav');
  bottomNav.id = 'mobile-bottom-nav';
  bottomNav.className = 'mobile-bottom-nav';
  bottomNav.innerHTML = bottomItems
    .map(
      (n) =>
        `<a href="${n.href}" data-nav="${n.href}" class="mobile-tab ${path === n.href ? 'active' : ''}">${n.icon}<span>${n.shortLabel}</span></a>`,
    )
    .join('');
  document.body.appendChild(bottomNav);

  const mainNav = document.getElementById('main-nav');
  const hamburgerBtn = document.getElementById('hamburger-btn');

  hamburgerBtn?.addEventListener('click', () => {
    const isOpen = mainNav?.classList.toggle('open');
    hamburgerBtn.setAttribute('aria-expanded', isOpen ? 'true' : 'false');
  });

  document.querySelectorAll('[data-nav]').forEach((a) => {
    a.addEventListener('click', (e) => {
      e.preventDefault();
      mainNav?.classList.remove('open');
      hamburgerBtn?.setAttribute('aria-expanded', 'false');
      navigate(a.dataset.nav);
    });
  });

  document.getElementById('logout-btn')?.addEventListener('click', async () => {
    mainNav?.classList.remove('open');
    await api.post('/auth/logout', {});
    setState({ user: null });
    toast('Anda telah keluar');
    boot();
  });
}

function renderShell(renderCenter) {
  renderTopbar();
  const u = state.user;
  rootEl.innerHTML = `
    <div class="layout-3col">
      <aside class="sidebar-sticky left-rail">
        <div class="card profile-cover-card">
          <div class="profile-cover-banner"></div>
          <div class="profile-cover-body stack">
            ${avatarHtml(u.full_name, u.gender, u.avatar_url, 'profile-avatar-overlap')}
            <div>
              <strong style="display:block; font-size:1.02rem;">${escapeHtml(u.full_name)}</strong>
              <span class="muted">Angkatan ${u.graduation_year}</span>
            </div>
            <div class="row">
              ${genderBadge(u.gender)}
              <span class="badge">${escapeHtml(u.role.replace(/_/g, ' '))}</span>
            </div>
            <div class="muted">${escapeHtml(u.headline || u.current_role || 'Alumni Ma\'had')}</div>
            <div class="muted">${escapeHtml([u.current_institution, u.city].filter(Boolean).join(' · '))}</div>
            <button class="btn btn-secondary btn-sm" id="left-profile-btn">Kelola Profil &amp; Sanad</button>
          </div>
        </div>
      </aside>

      <section id="center-pane" class="main-column"></section>

      <aside class="sidebar-sticky right-rail">
        <div class="card stack" id="right-agenda-card">
          <h3 class="card-title" style="margin:0;">Agenda Terdekat</h3>
          <div class="muted">Memuat agenda...</div>
        </div>
        <div class="card stack" id="right-news-card">
          <h3 class="card-title" style="margin:0;">Kabar Ma'had &amp; Program</h3>
          <div class="muted">Memuat kabar...</div>
        </div>
      </aside>
    </div>
  `;

  document.getElementById('left-profile-btn')?.addEventListener('click', () => navigate('/profile'));
  const center = document.getElementById('center-pane');
  renderCenter(center);
  loadRightRail();
}

async function loadRightRail() {
  try {
    const [events, news, programs] = await Promise.all([
      api.get('/events'),
      api.get('/announcements'),
      api.get('/mahad-programs'),
    ]);

    const agendaCard = document.getElementById('right-agenda-card');
    if (agendaCard) {
      agendaCard.innerHTML = `
        <div class="row-between">
          <h3 class="card-title" style="margin:0;">Agenda Terdekat</h3>
          <a href="/opportunities" class="muted" id="rail-events-link">Semua</a>
        </div>
        ${
          events.length === 0
            ? `<span class="muted">Belum ada agenda terjadwal.</span>`
            : events
                .slice(0, 3)
                .map(
                  (ev) => `
              <div class="list-item">
                <strong style="font-size:0.88rem;">${escapeHtml(ev.title)}</strong>
                <div class="muted">${escapeHtml(ev.start_time)} · ${escapeHtml(ev.city)}</div>
              </div>`,
                )
                .join('')
        }
      `;
      document.getElementById('rail-events-link')?.addEventListener('click', (e) => {
        e.preventDefault();
        navigate('/opportunities');
      });
    }

    const newsCard = document.getElementById('right-news-card');
    if (newsCard) {
      newsCard.innerHTML = `
        <div class="row-between">
          <h3 class="card-title" style="margin:0;">Kabar &amp; Program Ma'had</h3>
          <a href="/community" class="muted" id="rail-news-link">Semua</a>
        </div>
        ${news
          .slice(0, 2)
          .map(
            (n) => `
          <div class="list-item">
            <strong style="font-size:0.88rem;">${escapeHtml(n.title)}</strong>
            <div class="muted">${escapeHtml(n.summary)}</div>
          </div>`,
          )
          .join('')}
        ${programs
          .slice(0, 2)
          .map(
            (pr) => `
          <div class="list-item">
            <span class="badge success">Program Resmi</span>
            <div style="font-size:0.86rem; font-weight:600; margin-top:0.2rem;">${escapeHtml(pr.title)}</div>
          </div>`,
          )
          .join('')}
      `;
      document.getElementById('rail-news-link')?.addEventListener('click', (e) => {
        e.preventDefault();
        navigate('/community');
      });
    }
  } catch {
    // Abaikan error minor pada panel samping
  }
}

function setupRoutes() {
  registerRoute('/', () => renderShell((c) => renderFeedView(c)));
  registerRoute('/directory', () => renderShell((c) => renderDirectoryView(c)));
  registerRoute('/map', () => renderShell((c) => renderMapView(c)));
  registerRoute('/network', () => renderShell((c) => renderNetworkView(c)));
  registerRoute('/opportunities', () => renderShell((c) => renderOpportunitiesView(c)));
  registerRoute('/community', () => renderShell((c) => renderCommunityView(c)));
  registerRoute('/privacy-policy', () => renderShell((c) => renderPrivacyPolicyView(c)));
  registerRoute('/profile', () => renderShell((c) => renderProfileView(c, state.user?.id)));
  registerRoute('/alumni/:id', (params) => renderShell((c) => renderProfileView(c, params.id)));
  setNotFound(() => renderShell((c) => renderFeedView(c)));
}

async function boot() {
  if (window.location.pathname === '/privacy-policy') {
    try {
      const me = await api.get('/auth/me');
      setState({ user: me });
    } catch {
      setState({ user: null });
    }
    if (state.user) {
      setupRoutes();
      resolveRoute();
    } else {
      renderTopbar();
      renderPrivacyPolicyView(rootEl, () => {
        window.history.pushState({}, '', '/');
        boot();
      });
    }
    return;
  }

  try {
    const me = await api.get('/auth/me');
    setState({ user: me });
    setupRoutes();
    resolveRoute();
  } catch {
    setState({ user: null });
    renderTopbar();
    renderAuthView(rootEl, () => {
      setupRoutes();
      navigate('/');
    });
  }
}

boot();
