
# OpenCiRunResponse


## Properties

Name | Type
------------ | -------------
`idempotent` | boolean
`run` | [TestRun](TestRun.md)

## Example

```typescript
import type { OpenCiRunResponse } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "idempotent": null,
  "run": null,
} satisfies OpenCiRunResponse

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as OpenCiRunResponse
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


