package plan

import (
	"slices"
	"testing"
)

func TestBatch(t *testing.T) {
	tasks := []Task{
		{"extract", nil, 2}, {"verify", []string{"extract"}, 1},
		{"archive", nil, 2}, {"log", nil, 1},
	}
	for _, tc := range []struct {
		name   string
		done   map[string]bool
		budget int
		want   []string
	}{
		{"pending prerequisite", nil, 3, []string{"extract", "log"}},
		{"completed prerequisite", map[string]bool{"extract": true}, 3, []string{"verify", "archive"}},
		{"zero budget", nil, 0, nil},
	} {
		t.Run(tc.name, func(t *testing.T) {
			got, err := Pick(tasks, tc.done, tc.budget)
			if err != nil || !slices.Equal(got, tc.want) {
				t.Fatalf("got %v, %v; want %v", got, err, tc.want)
			}
		})
	}
}
func TestInvalidInput(t *testing.T) {
	if _, err := Pick(nil, nil, -1); err == nil {
		t.Fatal("negative capacity accepted")
	}
	duplicate := []Task{{"extract", nil, 1}, {"extract", nil, 1}}
	if got, err := Pick(duplicate, nil, 2); err == nil || len(got) != 0 {
		t.Fatal("duplicate yielded a batch")
	}
}
