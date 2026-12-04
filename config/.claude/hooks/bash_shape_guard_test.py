import unittest

from bash_shape_guard import violation


class AllowTest(unittest.TestCase):
    def test_single_command(self):
        self.assertIsNone(violation("git -C /repo status -s"))

    def test_pipe_and_redirect(self):
        self.assertIsNone(violation("git log --oneline | head -5"))
        self.assertIsNone(violation("git commit -q -m 'x' > /tmp/out 2>&1"))

    def test_separators_inside_quotes(self):
        self.assertIsNone(violation("rg -n 'a && b; c' src"))
        self.assertIsNone(violation('git commit -m "feat: a; b\n\nCo-Authored-By: x"'))

    def test_dollar_inside_single_quotes(self):
        self.assertIsNone(violation("awk '{print $2}' file"))

    def test_exit_status(self):
        self.assertIsNone(violation('echo "exit=$?"'))

    def test_line_continuation(self):
        self.assertIsNone(violation("gh pr create \\\n  --title x"))

    def test_escape_hatch(self):
        self.assertIsNone(violation("for f in a b; do echo $f; done # allow-compound"))


class DenyTest(unittest.TestCase):
    def test_chain(self):
        self.assertIsNotNone(violation("cd /repo && git status"))
        self.assertIsNotNone(violation("git add a; git commit -m x"))
        self.assertIsNotNone(violation("test -f a || echo no"))

    def test_multiline(self):
        self.assertIsNotNone(violation("git status\ngit log"))

    def test_assignment(self):
        self.assertIsNotNone(violation("T=/repo git -C $T status"))

    def test_expansion(self):
        self.assertIsNotNone(violation("git -C $T status"))
        self.assertIsNotNone(violation('echo "${HOME}"'))
        self.assertIsNotNone(violation("echo $(date)"))
        self.assertIsNotNone(violation("echo `date`"))

    def test_heredoc(self):
        self.assertIsNotNone(violation("git commit -F - <<'EOF'"))

    def test_control_flow(self):
        self.assertIsNotNone(violation("for f in *.md"))

    def test_nested_shell(self):
        self.assertIsNotNone(violation("zsh -c 'cd /repo && mise run test'"))
        self.assertIsNotNone(violation("bash -lc 'make'"))
        self.assertIsNotNone(violation("eval foo"))


if __name__ == "__main__":
    unittest.main()
