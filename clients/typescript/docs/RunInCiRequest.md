
# RunInCiRequest

Trigger a GitHub workflow_dispatch for selected cases / a prior suite.

## Properties

Name | Type
------------ | -------------
`case_ids` | Array&lt;string&gt;
`case_keys` | Array&lt;string&gt;
`repo_id` | string
`run_name` | string
`source_run_id` | string

## Example

```typescript
import type { RunInCiRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_ids": null,
  "case_keys": null,
  "repo_id": null,
  "run_name": null,
  "source_run_id": null,
} satisfies RunInCiRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RunInCiRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


