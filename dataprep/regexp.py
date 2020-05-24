from typing import List
import re
from functools import cached_property


class AbstractMatcher(object):
    @cached_property
    def _pattern(self) -> re.Pattern:
        return self.pattern()

    def pattern(self) -> re.Pattern:
        raise NotImplementedError

    def preprocess_line(self, line: str):
        return line

    def process_match(self, raw_match):
        return raw_match

    def findall(self, line: str):
        return self._pattern.findall(line)

    def execute(self, raw_line: str):
        ret = []
        preprocessed_line = self.preprocess_line(raw_line)
        matches = self.findall(preprocessed_line)
        for raw_m in matches:
            ret.append(self.process_match(raw_m))
        return ret


class SearchMatcher(AbstractMatcher):
    def findall(self, line):
        m = self._pattern.search(line)
        if m is None:
            return []
        return [m]
