
# StartCiRunRequest


## Properties

Name | Type
------------ | -------------
`branch` | string
`commit` | string
`job_url` | string
`pipeline_url` | string

## Example

```typescript
import type { StartCiRunRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "branch": null,
  "commit": null,
  "job_url": null,
  "pipeline_url": null,
} satisfies StartCiRunRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as StartCiRunRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


