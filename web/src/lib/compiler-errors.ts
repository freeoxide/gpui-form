import dependsOnSelf from "../../../crates/gpui-form-derive/tests/ui/depends_on_self.stderr?raw";
import mixedPaths from "../../../crates/gpui-form-derive/tests/ui/form_path_types_do_not_mix.stderr?raw";
import unknownSibling from "../../../crates/gpui-form-derive/tests/ui/required_if_unknown_sibling.stderr?raw";
import { diagnostics } from "#src/lib/diagnostics.ts";
import { repository } from "#src/site.ts";

export const compileTests = `${repository}/tree/master/crates/gpui-form-derive/tests/ui`;

export const compilerErrors = [
  { file: "form_path_types_do_not_mix.rs", errors: diagnostics(mixedPaths) },
  { file: "required_if_unknown_sibling.rs", errors: diagnostics(unknownSibling) },
  { file: "depends_on_self.rs", errors: diagnostics(dependsOnSelf) },
];
