export function escapeHtml(str) {
  if (str === null || str === undefined) return '';
  return String(str)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

export function initials(name) {
  return (name || 'A')
    .trim()
    .split(/\s+/)
    .slice(0, 2)
    .map((w) => w[0]?.toUpperCase() || '')
    .join('');
}

export function toast(message, isError = false) {
  const root = document.getElementById('toast-root');
  if (!root) return;
  const item = document.createElement('div');
  item.className = `toast ${isError ? 'error' : ''}`;
  item.textContent = message;
  root.appendChild(item);
  setTimeout(() => item.remove(), 3500);
}

export function openModal(title, bodyHtml, onMount) {
  const root = document.getElementById('modal-root');
  if (!root) return;
  root.innerHTML = `
    <div class="modal-backdrop" id="modal-backdrop">
      <div class="modal-box">
        <div class="row-between" style="margin-bottom:0.85rem;">
          <h3 style="margin:0;">${escapeHtml(title)}</h3>
          <button class="btn btn-secondary btn-sm" id="modal-close-btn">Tutup</button>
        </div>
        <div id="modal-body">${bodyHtml}</div>
      </div>
    </div>
  `;
  const close = () => {
    root.innerHTML = '';
  };
  document.getElementById('modal-close-btn')?.addEventListener('click', close);
  document.getElementById('modal-backdrop')?.addEventListener('click', (e) => {
    if (e.target.id === 'modal-backdrop') close();
  });
  if (onMount) onMount(close);
}

export function genderBadge(gender) {
  const label = gender === 'akhwat' ? 'Akhwat' : 'Ikhwan';
  return `<span class="badge ${escapeHtml(gender)}">${label}</span>`;
}

export function avatarHtml(name, gender, avatarUrl, extraClass = '') {
  const cls = `avatar ${gender === 'akhwat' ? 'akhwat' : ''} ${extraClass}`.trim();
  if (avatarUrl) {
    return `<div class="${cls}" style="overflow:hidden; padding:0;"><img src="${escapeHtml(avatarUrl)}" alt="${escapeHtml(name)}" style="width:100%; height:100%; object-fit:cover; display:block;" /></div>`;
  }
  return `<div class="${cls}">${initials(name)}</div>`;
}
