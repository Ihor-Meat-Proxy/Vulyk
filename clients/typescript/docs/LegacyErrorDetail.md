
# LegacyErrorDetail

Nested error object retained for backward compatibility with clients that parse `{ \"error\": { \"code\", \"message\" } }`.

## Properties

Name | Type
------------ | -------------
`code` | string
`message` | string
`reset_at` | Date

## Example

```typescript
import type { LegacyErrorDetail } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "code": null,
  "message": null,
  "reset_at": null,
} satisfies LegacyErrorDetail

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as LegacyErrorDetail
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


