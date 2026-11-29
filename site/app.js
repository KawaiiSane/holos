(() => {
  const orb = document.querySelector(".hero__orb");
  if (orb) {
    const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (!reduce) {
      window.addEventListener(
        "pointermove",
        (e) => {
          const x = (e.clientX / window.innerWidth - 0.5) * 24;
          const y = (e.clientY / window.innerHeight - 0.5) * 18;
          orb.style.setProperty("--parallax-x", `${x}px`);
          orb.style.setProperty("--parallax-y", `${y}px`);
        },
        { passive: true }
      );
    }
  }

  const reveals = document.querySelectorAll(".reveal");
  if (reveals.length && "IntersectionObserver" in window) {
    const io = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (entry.isIntersecting) {
            entry.target.classList.add("is-visible");
            io.unobserve(entry.target);
          }
        }
      },
      { threshold: 0.12, rootMargin: "0px 0px -8% 0px" }
    );
    reveals.forEach((el) => io.observe(el));
  } else {
    reveals.forEach((el) => el.classList.add("is-visible"));
  }

  const toggle = document.querySelector(".nav__toggle");
  const links = document.querySelector(".nav__links");
  if (toggle && links) {
    toggle.addEventListener("click", () => {
      const open = links.classList.toggle("is-open");
      toggle.setAttribute("aria-expanded", open ? "true" : "false");
    });
  }

  const sideBtn = document.querySelector("[data-side-toggle]");
  const side = document.getElementById("course-side");
  if (sideBtn && side) {
    sideBtn.addEventListener("click", () => {
      side.classList.toggle("is-open");
    });
  }
})();
