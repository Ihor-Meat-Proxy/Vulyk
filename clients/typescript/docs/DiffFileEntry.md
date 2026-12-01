
# DiffFileEntry


## Properties

Name | Type
------------ | -------------
`additions` | number
`approx_tokens` | number
`deletions` | number
`patch` | string
`path` | string
`status` | string

## Example

```typescript
import type { DiffFileEntry } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "additions": null,
  "approx_tokens": null,
  "deletions": null,
  "patch": null,
  "path": null,
  "status": null,
} satisfies DiffFileEntry

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as DiffFileEntry
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


