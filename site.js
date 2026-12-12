// Click-to-play for gallery videos; pause button for the header video.
(function () {
  var reduce = window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches;
  document.querySelectorAll('.frame video').forEach(function (v) {
    var b = v.parentNode.querySelector('.play');
    if (!b) return;
    v.removeAttribute('controls');
    b.hidden = false;
    b.addEventListener('click', function () {
      b.hidden = true;
      v.controls = true;
      v.play();
      v.focus();
    });
  });
  var hero = document.getElementById('hero-video');
  var t = document.getElementById('hero-toggle');
  if (hero && t) {
    var paused = t.getAttribute('data-paused'), playing = t.getAttribute('data-playing');
    var sync = function () { t.setAttribute('aria-label', hero.paused ? paused : playing); t.textContent = hero.paused ? '▶' : '❚❚'; };
    if (reduce) { hero.removeAttribute('autoplay'); hero.pause(); }
    t.hidden = false;
    t.addEventListener('click', function () { if (hero.paused) hero.play(); else hero.pause(); });
    hero.addEventListener('play', sync); hero.addEventListener('pause', sync); sync();
  }
})();
