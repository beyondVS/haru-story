const params = new URLSearchParams(location.search)
const links = [...document.querySelectorAll('[data-screen]')]
const selected =
  links.find((link) => link.dataset.screen === params.get('screen')) ?? links[0]
const screen = selected.dataset.screen

if (params.get('theme') === 'sage') {
  const stylesheet = document.createElement('link')
  stylesheet.rel = 'stylesheet'
  stylesheet.href = '../theme-sage.css'
  document.head.append(stylesheet)
  for (const link of links) {
    const url = new URL(link.href)
    url.searchParams.set('theme', 'sage')
    link.href = url
  }
}

selected.setAttribute('aria-current', 'page')
const layout = document.getElementById('page-layout').content.cloneNode(true)
const screenTemplate = document.getElementById(screen)
const example = screenTemplate.content.cloneNode(true)
layout.firstElementChild.dataset.layout = screenTemplate.dataset.layout

for (const region of layout.querySelectorAll('[data-region]')) {
  const source = example.querySelector(`[data-fill="${region.dataset.region}"]`)
  if (source) {
    region.replaceChildren(...source.childNodes)
  } else {
    region.hidden = true
  }
}

document.getElementById('preview').replaceChildren(layout)

document.title = `하루의 이야기 · ${document.getElementById('screen-title').textContent}`
