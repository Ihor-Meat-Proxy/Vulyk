
# IngestRequest


## Properties

Name | Type
------------ | -------------
`artifacts` | object
`async_mode` | boolean
`content` | string
`created_by_name` | string
`dry_run` | boolean
`environment` | object
`format` | string
`source` | string

## Example

```typescript
import type { IngestRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "artifacts": null,
  "async_mode": null,
  "content": null,
  "created_by_name": null,
  "dry_run": null,
  "environment": null,
  "format": null,
  "source": null,
} satisfies IngestRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as IngestRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


