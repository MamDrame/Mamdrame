// Package plan selects a single batch of jobs against a resource budget.
package plan

import "fmt"

type Task struct {
	ID       string
	Requires []string
	Units    int
}

// Pick chooses a deterministic first-fit batch in input order.
// Only tasks finished before this batch can satisfy prerequisites.
func Pick(tasks []Task, finished map[string]bool, capacity int) ([]string, error) {
	if capacity < 0 {
		return nil, fmt.Errorf("negative capacity")
	}
	seen := make(map[string]bool)
	var selected []string
	for _, t := range tasks {
		if t.ID == "" || t.Units < 1 || seen[t.ID] {
			return nil, fmt.Errorf("invalid task %q", t.ID)
		}
		seen[t.ID] = true
		if finished[t.ID] || t.Units > capacity {
			continue
		}
		ready := true
		for _, dep := range t.Requires {
			if !finished[dep] {
				ready = false
				break
			}
		}
		if ready {
			selected = append(selected, t.ID)
			capacity -= t.Units
		}
	}
	return selected, nil
}
