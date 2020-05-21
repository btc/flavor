package main

import (
	"fmt"
	"log"
	"os"
	"os/exec"
	"path/filepath"
)

func main() {
	if err := run(); err != nil {
		log.Fatal(err)
	}
}

func run() error {
	input := os.Args[len(os.Args)-1]

	const min, max = 16, 512

	const dir = "icon.iconset"

	if err := os.RemoveAll(dir); err != nil {
		return err
	}
	if err := os.Mkdir(dir, os.ModePerm); err != nil {
		return err
	}

	for i := min; i <= max; i = i * 2 {
		if i == 64 {
			continue
		}
		for j, x := range []string{"", "@2x"} {
			j = j + 1
			cmd := exec.Command(
				"sh", "aspect",
				fmt.Sprintf("%dx%d", i*j, i*j),
				"-m", "crop",
				input,
				filepath.Join(
					dir,
					fmt.Sprintf("icon_%dx%d%s.png", i, i, x),
				),
			)
			if err := cmd.Run(); err != nil {
				return err
			}
		}
	}

	return nil
}
