+++
id = "01M9NBSCRNYC02A23MNS9QMR7K"
title = "Design-file loaders in crunk-rules share one load_dir skeleton"
type = "chore"
category = "todo"
priority = "medium"
points = 3
parent = "01M963JGH7Y2B8R40XTJFW5WA9"
reporter = "lognd"
created = "2026-12-12T14:51:21Z"
updated = "2026-12-23T02:19:38Z"
persona = "frob maintainer"
capability = "load crunk design files through one capped directory loader"
outcome_text = "Six crunk-rules loaders share one load_dir skeleton, so a cap or error-shape fix lands once."

[[acceptance]]
text = "Given a design dir with more than 1000 files When any crunk-rules loader runs Then it caps and reports left-out files like crunk-spec"
bound = false
+++

Copies: crunk-rules/src/screen_files.rs, flow_files.rs, token_files.rs, component_files.rs, content_files.rs, scene_files.rs each repeat read_dir + suffix filter + sort + crunk_spec::read_design_file + parse + DesignFileProblem push. They bypass crunk-spec cap_names (MAX_DIR_FILES=1000) and left_out_message, so no file-count cap. Proposed home: crunk_rules generic load_dir<T>(spec, dir, suffix, parse) with the cap.
