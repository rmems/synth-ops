# Factory code for synth-ops

This directory owns the Python implementation and regression tests for operational recovery, deployment, incident response, reliability and idempotency. The packages are `cer`, `cst`, `dbc`, `dlk`, `ewr`, `gor`, `iac`, `irc`, `kcl`, `obs`, `pay`, `pkg`, `qbp`, `rlb`, `wsr`.

The 132 Python files came unchanged from [Synthetic Factory at 94f7a20a](https://github.com/rmems/synthetic-factory/tree/94f7a20a1a437fe615a89a53b3aed39b3e8902cc). Their paths below this directory match the original paths. Factory supplies the shared Python runtime, catalogs, schemas and test helpers. The [Apache license](LICENSE) and [notice](NOTICE) apply to this directory. The original data restrictions still apply. Replay gives no training or publication permission.

## Run the 36 test modules offline

Use Python 3.15 on Linux or WSL. From this repository's root, point `factory` at a local full clone with the pinned commit. The commands create a separate temporary checkout and copy this repository's Python code over the historical version. Local edits to the Python files are included.

```sh
set -eu
factory=../synthetic-factory
work=$(mktemp -d)
git clone --quiet --no-hardlinks --no-checkout "$factory" "$work/replay"
git -C "$work/replay" checkout --quiet --detach 94f7a20a1a437fe615a89a53b3aed39b3e8902cc
cp -R factory/pipelines factory/tests "$work/replay/"
(
    cd "$work/replay"
    PYTHONPATH=.:tests python3.15 -B -m unittest -q -b test_cer_mill_runner test_cer_mill_usage_burst test_cst \
        test_cst_catalog_binding test_dbc test_dbc_catalog_extract_branches \
        test_dbc_public_branches test_dlk_catalog_refusals test_dlk_mill \
        test_ewr test_ewr_cli_branches test_gor \
        test_gor_catalog_helpers test_iac test_iac_public_branches \
        test_irc test_irc_family_check test_kcl \
        test_kcl_cli_branches test_obs test_obs_catalog_branches \
        test_obs_cli_branches test_obs_public_branches test_pay \
        test_pay_archive_b_literals test_pay_contract_import_forms test_pkg \
        test_pkg_spec_extraction test_qbp test_qbp_catalog_ast \
        test_qbp_cli_branches test_rlb_branches test_rlb_catalog \
        test_rlb_catalog_identity test_wsr test_wsr_cli_branches
)
```

For a source-only comparison, run `git -C "$work/replay" diff --exit-code -- pipelines tests` after the first import. Optional archive checks need Factory's `origin/legacy-mill-lane` or local AST fixtures. Never run historical publisher scripts. Use [Factory's domain assembly command](https://github.com/rmems/synthetic-factory/blob/main/docs/domain-sources.md) to test the current integration against the other repositories.
