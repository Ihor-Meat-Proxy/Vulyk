
# FlakyCase


## Properties

Name | Type
------------ | -------------
`case_id` | string
`case_key` | string
`failures` | number
`flake_score` | number
`last_statuses` | Array&lt;string&gt;
`passes` | number
`runs_seen` | number
`title` | string

## Example

```typescript
import type { FlakyCase } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_id": null,
  "case_key": null,
  "failures": null,
  "flake_score": null,
  "last_statuses": null,
  "passes": null,
  "runs_seen": null,
  "title": null,
} satisfies FlakyCase

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as FlakyCase
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


