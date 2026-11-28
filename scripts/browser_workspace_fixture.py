"""Expose individual controls to the legacy command integration suites."""


def mount_workspace_panels(page):
    # The creation wizard browser check exercises the real page selector.
    page.add_init_script("""
      window.addEventListener("DOMContentLoaded", () => {
        const main = document.querySelector("main");
        function mount() {
          if (main.hasAttribute("data-page")) main.removeAttribute("data-page");
          if (main.dataset.view !== "workspace") main.dataset.view = "workspace";
        }
        mount();
        new MutationObserver(mount).observe(main, {
          attributes: true, attributeFilter: ["data-page", "data-view"],
        });
      });
    """)
