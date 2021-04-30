all:
	echo 1

# NB: Makefile is intended to be organized in accordance with this guide, but
# it may not be there yet in many ways:
# https://www.oreilly.com/library/view/managing-projects-with/0596006101/ch06.html

include Makefile.apple
include Makefile.etl
include Makefile.python
include Makefile.service
