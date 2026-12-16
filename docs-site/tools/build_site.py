"""Run the MkDocs command line with three-letter language codes accepted.

mkdocs-static-i18n 1.3.1 accepts only two-letter language codes ("en", "pt-BR"), both in
its configuration and when it decides which docs folders are languages. The app ships
languages whose only ISO 639 code has three letters ("wuu", "yue", "pcm", "arz"...),
which BCP 47 allows. This wrapper widens the plugin's pattern before MkDocs reads the
configuration, then hands over to the normal MkDocs command line.

Usage, from the repository root:
    docs-site/.venv/bin/python docs-site/tools/build_site.py build --clean -f docs-site/mkdocs.yml
    docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
"""

import re
import sys

import mkdocs_static_i18n.config as i18n_config
import mkdocs_static_i18n.folder as i18n_folder
import mkdocs_static_i18n.suffix as i18n_suffix

RE_LOCALE = re.compile(r"(^[a-z]{2,3}(-[A-Za-z]{4})?(-[A-Z]{2})?$)|(^[a-z]{2,3}_[A-Z]{2}$)")

for module in (i18n_config, i18n_folder, i18n_suffix):
    module.RE_LOCALE = RE_LOCALE

from mkdocs.__main__ import cli  # noqa: E402  (must load after the patch)

if __name__ == "__main__":
    sys.exit(cli())
