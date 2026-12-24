import type { SignupStrings, StateKey } from "#src/lib/signup-source.ts";
import {
  acceptsAge,
  changedFields,
  emptySignup,
  failingRules,
  fieldNames,
  inOrder,
  rejectedSignup,
  rules,
  textOrNone,
  type FieldName,
  type RuleId,
  type Signup,
} from "#src/lib/signup.ts";

export type LocaleCode = "en" | "fr" | "zh";
export type SignupLocales = Readonly<Record<LocaleCode, SignupStrings>>;

const localeCodes: readonly LocaleCode[] = ["en", "fr", "zh"];
const submitDelay = 700;

export interface FormView {
  readonly signup: Signup;
  readonly baseline: Signup;
  readonly touched: ReadonlySet<FieldName>;
  readonly attempts: number;
}

export function readouts({ signup, baseline, touched, attempts }: FormView): Record<StateKey, string> {
  const changed = changedFields(baseline, signup);
  return {
    dirty: String(changed.length > 0),
    valid: String(failingRules(signup).length === 0),
    submit_count: String(attempts),
    changed: changed.join(", "),
    touched: inOrder(touched).join(", "),
  };
}

export const rejectedView: FormView = {
  signup: rejectedSignup,
  baseline: emptySignup,
  touched: new Set(changedFields(emptySignup, rejectedSignup)),
  attempts: 1,
};

class SignupForm {
  readonly #root: HTMLElement;
  readonly #locales: SignupLocales;
  #touched = new Set<FieldName>(rejectedView.touched);
  #baseline = rejectedView.baseline;
  #attempts = rejectedView.attempts;
  #errorsShown = true;
  #status: "invalid" | "saved" | undefined = "invalid";
  #locale: LocaleCode = "en";
  #age = String(rejectedSignup.age);
  #timer: number | undefined;

  constructor(root: HTMLElement, locales: SignupLocales) {
    this.#root = root;
    this.#locales = locales;
  }

  #input(name: string): HTMLInputElement | null {
    return this.#root.querySelector<HTMLInputElement>(`input[name="${name}"]`);
  }

  #text = (name: string): string | null => textOrNone(this.#input(name)?.value ?? "");

  #read(): Signup {
    const age = this.#text("age");
    return {
      username: this.#text("username"),
      email: this.#text("email"),
      age: age === null ? null : Number(age),
      newsletter: this.#input("newsletter")?.checked ?? false,
      code: this.#text("code"),
      city: this.#text("city"),
      zip: this.#text("zip"),
    };
  }

  #showErrors(failing: readonly RuleId[]): void {
    const { errors } = this.#locales[this.#locale];
    for (const line of this.#root.querySelectorAll<HTMLElement>("[data-rule]")) {
      line.toggleAttribute(
        "data-failing",
        failing.some((id) => id === line.dataset.rule),
      );
    }
    for (const output of this.#root.querySelectorAll<HTMLElement>("[data-error]")) {
      const rule = failing.find((id) => rules[id].field === output.dataset.error);
      output.textContent = rule ? errors[rules[rule].message] : "";
      const control = this.#root.querySelector(`[aria-describedby="${output.id}"]`);
      if (rule) control?.setAttribute("aria-invalid", "true");
      else control?.removeAttribute("aria-invalid");
    }
  }

  #render(): void {
    const { app, labels } = this.#locales[this.#locale];
    const signup = this.#read();
    this.#showErrors(this.#errorsShown ? failingRules(signup) : []);
    const words: Readonly<Record<string, string>> = { ...app, ...labels };
    for (const node of this.#root.querySelectorAll<HTMLElement>("[data-text]")) {
      const key = node.dataset.text === "submit" && this.#timer !== undefined ? "submitting" : node.dataset.text;
      node.textContent = words[key ?? ""] ?? "";
    }
    const state: Readonly<Record<string, string>> = readouts({
      signup,
      baseline: this.#baseline,
      touched: this.#touched,
      attempts: this.#attempts,
    });
    for (const node of this.#root.querySelectorAll<HTMLElement>("[data-readout]")) {
      node.textContent = state[node.dataset.readout ?? ""] ?? "";
    }
    const status = this.#root.querySelector("[data-status]");
    if (status) status.textContent = this.#status ? app[this.#status] : "";
    this.#root.querySelector("[type='submit']")?.setAttribute("aria-disabled", String(this.#timer !== undefined));
  }

  touch = (event: Event): void => {
    const { target } = event;
    const row = target instanceof Element ? target.closest<HTMLElement>("[data-field]") : null;
    const field = fieldNames.find((name) => name === row?.dataset.field);
    if (!field) return;
    if (target instanceof HTMLInputElement && target.name === "age") {
      if (!acceptsAge(target.value)) target.value = this.#age;
      this.#age = target.value;
    }
    this.#touched.add(field);
    this.#render();
  };

  submit = (event: Event): void => {
    event.preventDefault();
    if (this.#timer !== undefined) return;
    this.#attempts += 1;
    this.#errorsShown = true;
    const signup = this.#read();
    if (failingRules(signup).length > 0) this.#status = "invalid";
    else this.#timer = window.setTimeout(() => this.#save(signup), submitDelay);
    this.#render();
  };

  #save(signup: Signup): void {
    this.#timer = undefined;
    this.#baseline = signup;
    this.#status = "saved";
    this.#render();
  }

  reset = (): void => {
    this.stop();
    for (const name of ["username", "email", "age", "code", "city", "zip"]) {
      const input = this.#input(name);
      if (input) input.value = "";
    }
    const newsletter = this.#input("newsletter");
    if (newsletter?.checked) newsletter.click();
    this.#age = "";
    this.#touched.clear();
    this.#baseline = emptySignup;
    this.#attempts = 0;
    this.#errorsShown = false;
    this.#status = undefined;
    this.#render();
  };

  translate = (event: Event): void => {
    const button = event.currentTarget;
    const code = button instanceof HTMLElement ? button.dataset.locale : undefined;
    this.#locale = localeCodes.find((known) => known === code) ?? "en";
    for (const other of this.#root.querySelectorAll<HTMLElement>("[data-locale]")) {
      other.setAttribute("aria-pressed", String(other === button));
    }
    for (const node of this.#root.querySelectorAll<HTMLElement>("[data-localized]")) node.lang = this.#locale;
    this.#render();
  };

  stop = (): void => {
    window.clearTimeout(this.#timer);
    this.#timer = undefined;
  };
}

export function bindSignup(root: HTMLElement): () => void {
  const data = root.querySelector("[data-locales]")?.textContent;
  const form = root.querySelector("form");
  if (!data || !form) return () => {};
  const signup = new SignupForm(root, JSON.parse(data) as SignupLocales);
  const controller = new AbortController();
  const { signal } = controller;
  form.addEventListener("submit", signup.submit, { signal });
  form.addEventListener("input", signup.touch, { signal });
  form.addEventListener("change", signup.touch, { signal });
  form.addEventListener("focusout", signup.touch, { signal });
  root.querySelector("[data-reset]")?.addEventListener("click", signup.reset, { signal });
  for (const button of root.querySelectorAll("[data-locale]")) {
    button.addEventListener("click", signup.translate, { signal });
  }
  return () => {
    signup.stop();
    controller.abort();
  };
}
