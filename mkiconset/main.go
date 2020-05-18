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
	/*
			convert -resize 16x16 ../myimage.png icon_16x16.png
		convert -resize 32x32 ../myimage.png icon_16x16@2x.png
		convert -resize 32x32 ../myimage.png icon_32x32.png
		convert -resize 64x64 ../myimage.png icon_32x32@2x.png
		convert -resize 128x128 ../myimage.png icon_128x128.png
		convert -resize 256x256 ../myimage.png icon_128x128@2x.png
		convert -resize 256x256 ../myimage.png icon_256x256.png
		convert -resize 512x512 ../myimage.png icon_256x256@2x.png
		convert -resize 512x512 ../myimage.png icon_512x512.png
		convert -resize 1024x1024 ../myimage.png icon_512x512@2x.png
			fmt.Println("vim-go")
	*/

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
			/*
				cmd := exec.Command(
					"convert",
					"-resize",
					fmt.Sprintf("%d^x%d^", i*j, i*j),
					"-gravity", "center",
					input,
					filepath.Join(
						dir,
						fmt.Sprintf("icon_%dx%d%s.png", i, i, x),
					),
				)
			*/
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
