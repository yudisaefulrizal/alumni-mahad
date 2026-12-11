let cachedRegionData = null;

export async function loadRegionData() {
  if (cachedRegionData) return cachedRegionData;
  const res = await fetch('/assets/wilayah-kota.json');
  cachedRegionData = await res.json();
  return cachedRegionData;
}

export async function attachCityDatalist(inputEl, datalistId = 'wilayah-city-list') {
  if (!inputEl) return;
  const data = await loadRegionData();
  let dl = document.getElementById(datalistId);
  if (!dl) {
    dl = document.createElement('datalist');
    dl.id = datalistId;
    dl.innerHTML = data.cities
      .map((c) => `<option value="${c.name}">${c.province}</option>`)
      .join('');
    document.body.appendChild(dl);
  }
  inputEl.setAttribute('list', datalistId);
}

export async function mountRegionPicker(container, opts = {}) {
  const {
    provinceName = 'province',
    cityName = 'city',
    countryName = 'country',
    initialProvince = '',
    initialCity = '',
    initialCountry = 'Indonesia',
    required = false,
  } = opts;

  const data = await loadRegionData();
  const isAbroad = initialCountry && initialCountry.toLowerCase() !== 'indonesia';

  container.innerHTML = `
    <div class="row">
      <div class="field" style="flex:1;">
        <label>Provinsi / Wilayah</label>
        <select name="${provinceName}_select" class="rp-prov" ${required ? 'required' : ''}>
          <option value="">-- Pilih Provinsi --</option>
          ${data.provinces
            .slice()
            .sort((a, b) => a.name.localeCompare(b.name))
            .map((p) => `<option value="${p.code}">${p.name}</option>`)
            .join('')}
          <option value="__abroad__">Luar Negeri / Lainnya</option>
        </select>
      </div>
      <div class="field" style="flex:1;">
        <label>Kabupaten / Kota</label>
        <select name="${cityName}_select" class="rp-city" ${required ? 'required' : ''}>
          <option value="">-- Pilih Kab/Kota --</option>
        </select>
        <input type="text" class="rp-city-manual" placeholder="Nama kota (misal: Madinah)" style="display:none; margin-top:0.35rem;" />
      </div>
    </div>
    <input type="hidden" name="${provinceName}" class="rp-prov-val" value="${initialProvince || ''}" />
    <input type="hidden" name="${cityName}" class="rp-city-val" value="${initialCity || ''}" />
    ${countryName ? `<input type="hidden" name="${countryName}" class="rp-country-val" value="${initialCountry || 'Indonesia'}" />` : ''}
  `;

  const provSel = container.querySelector('.rp-prov');
  const citySel = container.querySelector('.rp-city');
  const cityManual = container.querySelector('.rp-city-manual');
  const provVal = container.querySelector('.rp-prov-val');
  const cityVal = container.querySelector('.rp-city-val');
  const countryVal = container.querySelector('.rp-country-val');

  function populateCities(provCode, selectedCityName = '') {
    const filtered = data.cities
      .filter((c) => c.province_code === provCode)
      .sort((a, b) => a.name.localeCompare(b.name));

    citySel.innerHTML = `<option value="">-- Pilih Kab/Kota --</option>` +
      filtered.map((c) => `<option value="${c.name}">${c.name}</option>`).join('');

    if (selectedCityName) {
      const match = filtered.find(
        (c) => c.name.toLowerCase() === selectedCityName.toLowerCase(),
      );
      if (match) {
        citySel.value = match.name;
        cityVal.value = match.name;
      }
    }
  }

  function setAbroadMode(enabled) {
    if (enabled) {
      citySel.style.display = 'none';
      citySel.removeAttribute('required');
      cityManual.style.display = 'block';
      if (required) cityManual.setAttribute('required', 'required');
      provVal.value = 'Luar Negeri';
      if (countryVal && countryVal.value === 'Indonesia') countryVal.value = '';
    } else {
      citySel.style.display = 'block';
      if (required) citySel.setAttribute('required', 'required');
      cityManual.style.display = 'none';
      cityManual.removeAttribute('required');
      if (countryVal) countryVal.value = 'Indonesia';
    }
  }

  provSel.addEventListener('change', () => {
    if (provSel.value === '__abroad__') {
      setAbroadMode(true);
      cityVal.value = cityManual.value;
      return;
    }
    setAbroadMode(false);
    const provObj = data.provinces.find((p) => p.code === provSel.value);
    provVal.value = provObj ? provObj.name : '';
    cityVal.value = '';
    populateCities(provSel.value);
  });

  citySel.addEventListener('change', () => {
    cityVal.value = citySel.value;
  });

  cityManual.addEventListener('input', () => {
    cityVal.value = cityManual.value.trim();
  });

  // Inisialisasi nilai awal jika ada
  if (isAbroad) {
    provSel.value = '__abroad__';
    setAbroadMode(true);
    cityManual.value = initialCity || '';
    cityVal.value = initialCity || '';
  } else if (initialProvince || initialCity) {
    let provObj = data.provinces.find(
      (p) => p.name.toLowerCase() === (initialProvince || '').toLowerCase(),
    );
    if (!provObj && initialCity) {
      const cityObj = data.cities.find(
        (c) => c.name.toLowerCase() === initialCity.toLowerCase(),
      );
      if (cityObj) {
        provObj = data.provinces.find((p) => p.code === cityObj.province_code);
      }
    }
    if (provObj) {
      provSel.value = provObj.code;
      provVal.value = provObj.name;
      populateCities(provObj.code, initialCity);
    }
  }
}
