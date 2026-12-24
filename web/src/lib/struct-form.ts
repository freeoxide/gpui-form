import {
  changedFields,
  defaultProfile,
  fieldNames,
  parseAge,
  textOrNone,
  patchText,
  pathList,
  type FieldName,
  type Profile,
} from "#src/lib/profile-state.ts";

function fieldOf(target: EventTarget | null): FieldName | undefined {
  const name = target instanceof Element ? target.closest<HTMLElement>("[data-field]")?.dataset.field : undefined;
  return fieldNames.find((field) => field === name);
}

export function bindStructForm(root: HTMLElement): () => void {
  const form = root.querySelector("form");
  if (!form) return () => {};
  const username = form.querySelector<HTMLInputElement>("#profile-username");
  const age = form.querySelector<HTMLInputElement>("#profile-age");
  const country = form.querySelector<HTMLSelectElement>("#profile-country");
  const subscribe = form.querySelector<HTMLInputElement>("[data-field='subscribe'] input");
  const controller = new AbortController();
  const { signal } = controller;
  const touched = new Set<FieldName>();
  let baseline: Profile = defaultProfile;

  const read = (): Profile => ({
    username: textOrNone(username?.value),
    age: parseAge(age?.value ?? ""),
    country: country?.value ?? defaultProfile.country,
    subscribe: subscribe?.checked ?? defaultProfile.subscribe,
  });

  const show = (key: string, text: string) => {
    const output = root.querySelector(`[data-readout='${key}']`);
    if (output) output.textContent = text;
  };

  const render = () => {
    const current = read();
    const changed = changedFields(baseline, current);
    show("dirty", String(changed.length > 0));
    show("changed", pathList(changed));
    show("touched", pathList(touched));
    show("patch", patchText(baseline, current));
  };

  const highlight = (field: FieldName | undefined) => {
    for (const line of root.querySelectorAll<HTMLElement>("[data-code-field]")) {
      line.toggleAttribute("data-active", line.dataset.codeField === field);
    }
  };

  const edited = (event: Event) => {
    const field = fieldOf(event.target);
    if (field) touched.add(field);
    render();
  };

  const reset = () => {
    if (username) username.value = baseline.username ?? "";
    if (age) age.value = baseline.age?.toString() ?? "";
    if (country) country.value = baseline.country;
    if (subscribe && read().subscribe !== baseline.subscribe) subscribe.click();
    touched.clear();
    render();
  };

  form.addEventListener("submit", (event) => event.preventDefault(), { signal });
  form.addEventListener("input", edited, { signal });
  form.addEventListener("change", edited, { signal });
  form.addEventListener("focusin", (event) => highlight(fieldOf(event.target)), { signal });
  form.addEventListener("focusout", edited, { signal });
  form.addEventListener("pointerover", (event) => highlight(fieldOf(event.target)), { signal });
  form.addEventListener("pointerleave", () => highlight(fieldOf(document.activeElement)), { signal });
  root.querySelector("[data-action='reset']")?.addEventListener("click", reset, { signal });
  root.querySelector("[data-action='sync']")?.addEventListener(
    "click",
    () => {
      baseline = read();
      render();
    },
    { signal },
  );

  return () => controller.abort();
}
