// Golden helper for tigr-tar: writes archives with Go's archive/tar and lists archives.
//
//	tar_golden write SPEC OUTDIR   writes go-ustar.tar go-pax.tar go-gnu.tar go-pax.tar.gz (+ .expected listings)
//	tar_golden list ARCHIVE OUT    writes the canonical listing of a .tar or .tar.gz
package main

import (
	"archive/tar"
	"bufio"
	"bytes"
	"compress/gzip"
	"fmt"
	"hash/crc32"
	"io"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"time"
)

type row struct {
	fmts, kind, name, link, uname, gname string
	mode, uid, gid, mtime, length, seed int64
}

func readSpec(path string) []row {
	f, err := os.Open(path)
	check(err)
	defer f.Close()
	var rows []row
	sc := bufio.NewScanner(f)
	for sc.Scan() {
		line := sc.Text()
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		p := strings.Split(line, "\t")
		dash := func(s string) string {
			if s == "-" {
				return ""
			}
			return s
		}
		num := func(s string, base int) int64 {
			v, err := strconv.ParseInt(s, base, 64)
			check(err)
			return v
		}
		rows = append(rows, row{fmts: p[0], kind: p[1], name: p[2], mode: num(p[3], 8), uid: num(p[4], 10), gid: num(p[5], 10),
			uname: dash(p[6]), gname: dash(p[7]), mtime: num(p[8], 10), link: dash(p[9]), length: num(p[10], 10), seed: num(p[11], 10)})
	}
	return rows
}

func body(length, seed int64) []byte {
	b := make([]byte, length)
	for i := int64(0); i < length; i++ {
		b[i] = byte((seed*131 + i*7 + (i>>8)*13) & 255)
	}
	return b
}

func check(err error) {
	if err != nil {
		fmt.Fprintln(os.Stderr, "error:", err)
		os.Exit(1)
	}
}

func listing(r io.Reader) string {
	tr := tar.NewReader(r)
	var sb strings.Builder
	for {
		h, err := tr.Next()
		if err == io.EOF {
			break
		}
		check(err)
		if h.Typeflag == tar.TypeXGlobalHeader {
			continue
		}
		hash := crc32.NewIEEE()
		_, err = io.Copy(hash, tr)
		check(err)
		fmt.Fprintf(&sb, "%c\t%s\t%d\t%d\t%d\t%d\t%s\t%s\t%d\t%s\t%08x\n", h.Typeflag, h.Name, h.Size, h.Mode, h.Uid, h.Gid, h.Uname, h.Gname, h.ModTime.Unix(), h.Linkname, hash.Sum32())
	}
	return sb.String()
}

func listFile(path string) string {
	f, err := os.Open(path)
	check(err)
	defer f.Close()
	head := make([]byte, 2)
	n, _ := io.ReadFull(f, head)
	f.Seek(0, 0)
	if n == 2 && head[0] == 0x1f && head[1] == 0x8b {
		z, err := gzip.NewReader(f)
		check(err)
		return listing(z)
	}
	return listing(f)
}

func writeArchive(rows []row, letter string, format tar.Format, out io.Writer) {
	tw := tar.NewWriter(out)
	for _, r := range rows {
		if !strings.Contains(r.fmts, letter) {
			continue
		}
		h := &tar.Header{Name: r.name, Mode: r.mode, Uid: int(r.uid), Gid: int(r.gid), Uname: r.uname, Gname: r.gname,
			ModTime: time.Unix(r.mtime, 0), Linkname: r.link, Format: format}
		var data []byte
		switch r.kind {
		case "f":
			h.Typeflag = tar.TypeReg
			data = body(r.length, r.seed)
			h.Size = int64(len(data))
		case "d":
			h.Typeflag = tar.TypeDir
		case "s":
			h.Typeflag = tar.TypeSymlink
		case "h":
			h.Typeflag = tar.TypeLink
		}
		check(tw.WriteHeader(h))
		if len(data) > 0 {
			_, err := tw.Write(data)
			check(err)
		}
	}
	check(tw.Close())
}

func main() {
	if len(os.Args) == 4 && os.Args[1] == "list" {
		check(os.WriteFile(os.Args[3], []byte(listFile(os.Args[2])), 0o644))
		return
	}
	if len(os.Args) == 4 && os.Args[1] == "write" {
		rows := readSpec(os.Args[2])
		dir := os.Args[3]
		check(os.MkdirAll(dir, 0o755))
		type job struct {
			name   string
			letter string
			format tar.Format
			gz     bool
		}
		for _, j := range []job{{"go-ustar.tar", "u", tar.FormatUSTAR, false}, {"go-pax.tar", "p", tar.FormatPAX, false}, {"go-gnu.tar", "g", tar.FormatGNU, false}, {"go-pax.tar.gz", "p", tar.FormatPAX, true}} {
			var buf bytes.Buffer
			writeArchive(rows, j.letter, j.format, &buf)
			data := buf.Bytes()
			if j.gz {
				var zb bytes.Buffer
				zw := gzip.NewWriter(&zb)
				zw.Write(data)
				zw.Close()
				data = zb.Bytes()
			}
			p := filepath.Join(dir, j.name)
			check(os.WriteFile(p, data, 0o644))
			check(os.WriteFile(p+".expected", []byte(listFile(p)), 0o644))
		}
		return
	}
	fmt.Fprintln(os.Stderr, "usage: tar_golden write SPEC OUTDIR | list ARCHIVE OUT")
	os.Exit(2)
}
