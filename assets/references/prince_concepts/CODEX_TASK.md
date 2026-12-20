# Crownwind — Prince Design Study (Codex Desktop)

You are acting as a character pixel artist and asset integration tool developer.

Workspace: `/home/smurat/Projects/crownwind-codex`; confirm current git branch and worktree status first. Do not modify or discard any prior changes. Read `AGENTS.md`, `docs/agent-boundaries.md`, `assets/ART_SPEC.md`, the approved princess assets, and `assets/references/prince_concepts/REFERENCE_NOTES.md`. Open/view all 3 reference PNGs before designing anything.

Goal: explore an ORIGINAL medieval prince design at the same art-quality tier as the approved princess. Treat these images as art-direction studies and not as pixel-accurate source sheets. Do not copy any copyrighted superhero costumes or insignia.

Key features: medium chestnut-brown hair; attractive youthful-adult face in a 3/4 portrait angle; layered midnight-blue/cream medieval tunic; segmented dark metal and leather forearm gauntlets emphasizing strength; deep burgundy cloak with subtle antique-gold trim and cloth volume; agile silhouette suitable for running and wall jumps.

Make a SINGLE strong main design study first, not 14 animations. Deliver an actual TRANSPARENT 64x96 PNG game master with a documented ground anchor/pivot, plus a matched 192x192 transparent portrait; if useful, make one second alternate study that changes a meaningful silhouette/color/cape feature (not just a hue shift). Generate a clear comparison sheet juxtaposing the new prince(s) at native-pixel scale with the EXISTING approved princess and an actual Windwood scene. Keep the original 64x96 grid constraints honest: preserve the important large shapes and do not pretend every fine line in the 1500px reference can survive at 64px width.

Mandatory checks: inspect the images you generated visually, not only dimensions; eyes/face must remain natural and aligned, gauntlets recognizable, cape silhouette clean, feet pivot aligned, front/body orientation consistent. Validate transparency and PNG dimensions. Make generation reproducible where practical but prioritize actual image quality over mechanically perfect procedural output. Do not simply crop and resize the concept sheets as final art.

Allowed edits: `assets/**`, `content/**` only if necessary, `crates/asset_pipeline/**` only if necessary. Do not touch Claude's gameplay code, shared schemas, root Cargo config, GitHub workflows, the existing approved princess, or previous prince assets. Write new files with clear versioned names.

Write concise report under `crates/asset_pipeline/PRINCE_STUDY_REPORT.md` listing files, dimensions, technique, limitations and tests. Commit on current Codex agent branch if permitted; no sudo, no destructive commands, no push, no merge. STOP for user visual approval before idle/run/jump/fall animation.
