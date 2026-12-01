
# StatusCounts


## Properties

Name | Type
------------ | -------------
`blocked` | number
`error` | number
`failed` | number
`other` | number
`passed` | number
`retest` | number
`skipped` | number
`total` | number
`untested` | number

## Example

```typescript
import type { StatusCounts } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "blocked": null,
  "error": null,
  "failed": null,
  "other": null,
  "passed": null,
  "retest": null,
  "skipped": null,
  "total": null,
  "untested": null,
} satisfies StatusCounts

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as StatusCounts
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


